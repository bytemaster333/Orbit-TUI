use std::time::{Duration, Instant}; // Instant eklendi
use chrono::{DateTime, Local};

#[derive(Debug, Clone)]
pub struct AppState {
    pub block_height: u64,
    pub sync_status: bool,
    pub peer_count: u32,
    
    // YENİ EKLENEN ALANLAR
    pub latency: u128,          // Ms cinsinden gecikme
    pub gas_price: f64,         // Gwei cinsinden gaz fiyatı
    pub last_block_time: Instant, // Son blok ne zaman değişti?
    
    pub logs: Vec<LogEntry>,
    pub current_tab: Tab,
    pub last_update: DateTime<Local>,
    pub running: bool,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: DateTime<Local>,
    pub message: String,
    pub level: LogLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Logs,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            block_height: 0,
            sync_status: false,
            peer_count: 0,
            
            // YENİ ALANLARIN BAŞLANGIÇ DEĞERLERİ
            latency: 0,
            gas_price: 0.0,
            last_block_time: Instant::now(),
            
            logs: Vec::new(),
            current_tab: Tab::Overview,
            last_update: Local::now(),
            running: true,
        }
    }

    pub fn add_log(&mut self, message: &str, level: LogLevel) {
        self.logs.push(LogEntry {
            timestamp: Local::now(),
            message: message.to_string(),
            level,
        });
        if self.logs.len() > 100 {
            self.logs.remove(0);
        }
    }

    pub fn next_tab(&mut self) {
        self.current_tab = match self.current_tab {
            Tab::Overview => Tab::Logs,
            Tab::Logs => Tab::Overview,
        };
    }
}