use crate::app::{AppState, LogLevel};
use crate::args::Args;
use std::sync::Arc;
use std::time::Instant; // Zaman ölçümü için
use tokio::sync::Mutex;
use tokio::time::Duration;
use rand::Rng;
use serde_json::json;

pub async fn run_network_task(args: Args, state: Arc<Mutex<AppState>>) {
    let mut interval = tokio::time::interval(Duration::from_secs(args.interval));
    
    loop {
        interval.tick().await;

        if args.mock {
            update_mock_data(&state).await;
        } else {
            update_rpc_data(&state, &args.rpc_url).await;
        }

        let app_state = state.lock().await;
        if !app_state.running {
            break;
        }
    }
}

async fn update_mock_data(state: &Arc<Mutex<AppState>>) {
    let mut app_state = state.lock().await;
    let mut rng = rand::thread_rng();
    
    // Blok Yüksekliği değişirse zamanlayıcıyı sıfırla
    let old_height = app_state.block_height;
    app_state.block_height += 1;
    
    if app_state.block_height > old_height {
        app_state.last_block_time = Instant::now();
    }
    
    app_state.peer_count = rng.gen_range(0..100);
    
    // Rastgele Latency (20ms - 150ms arası)
    app_state.latency = rng.gen_range(20..150);
    
    // Rastgele Gas Price (0.01 - 0.1 Gwei)
    app_state.gas_price = rng.gen_range(0.01..0.10);

    if rng.gen_bool(0.1) {
        app_state.sync_status = !app_state.sync_status;
        let status = if app_state.sync_status { "Synced" } else { "Syncing" };
        app_state.add_log(&format!("Sync status changed to: {}", status), LogLevel::Info);
    }

    app_state.last_update = chrono::Local::now();
}

async fn update_rpc_data(state: &Arc<Mutex<AppState>>, rpc_url: &str) {
    let client = reqwest::Client::new();
    let start_time = Instant::now(); // Kronometreyi başlat

    // 1. Fetch Block Height
    let body = json!({
        "jsonrpc": "2.0", "method": "eth_blockNumber", "params": [], "id": 1
    });

    match client.post(rpc_url).json(&body).send().await {
        Ok(resp) => {
            // İsteğin dönüş süresini hesapla (Latency)
            let latency = start_time.elapsed().as_millis();
            
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(hex) = json["result"].as_str() {
                    let mut app_state = state.lock().await;
                    
                    app_state.latency = latency; // Latency'yi kaydet

                    if let Ok(height) = u64::from_str_radix(hex.trim_start_matches("0x"), 16) {
                        // Eğer yeni blok geldiyse zamanlayıcıyı güncelle
                        if height > app_state.block_height {
                            app_state.block_height = height;
                            app_state.last_block_time = Instant::now();
                        }
                        app_state.last_update = chrono::Local::now();
                    }
                }
            }
        }
        Err(e) => {
            let mut app_state = state.lock().await;
            app_state.add_log(&format!("RPC Error: {}", e), LogLevel::Error);
        }
    }

    // 2. Fetch Gas Price (YENİ)
    let body_gas = json!({
        "jsonrpc": "2.0", "method": "eth_gasPrice", "params": [], "id": 1
    });

    if let Ok(resp) = client.post(rpc_url).json(&body_gas).send().await {
        if let Ok(json) = resp.json::<serde_json::Value>().await {
            if let Some(hex) = json["result"].as_str() {
                let mut app_state = state.lock().await;
                // Wei'den Gwei'ye çevir (10^9'a böl)
                if let Ok(wei) = u128::from_str_radix(hex.trim_start_matches("0x"), 16) {
                    app_state.gas_price = wei as f64 / 1_000_000_000.0;
                }
            }
        }
    }

    // 3. Fetch Peer Count
    let body_peer = json!({
        "jsonrpc": "2.0", "method": "net_peerCount", "params": [], "id": 1
    });

    if let Ok(resp) = client.post(rpc_url).json(&body_peer).send().await {
        if let Ok(json) = resp.json::<serde_json::Value>().await {
            if let Some(hex) = json["result"].as_str() {
                let mut app_state = state.lock().await;
                if let Ok(count) = u32::from_str_radix(hex.trim_start_matches("0x"), 16) {
                    app_state.peer_count = count;
                }
            }
        }
    }
}