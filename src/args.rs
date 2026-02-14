use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Use mock data for testing UI without a real node
    #[arg(short, long)]
    pub mock: bool,

    /// Arbitrum Nitro RPC URL
    #[arg(short, long, default_value = "http://localhost:8547")]
    pub rpc_url: String,

    /// Data fetch interval in seconds
    #[arg(short, long, default_value_t = 1)]
    pub interval: u64,
}
