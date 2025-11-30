//! High-Frequency Async Trading Engine with Bollinger Bands
//!
//! A lightweight HFT engine in Rust capable of:
//! - Receiving real-time market data through WebSockets
//! - Running multiple Bollinger Bands strategies simultaneously
//! - Simulating trades with virtual portfolios
//! - Comparing strategy performance in real time
//!
//! ## Usage
//! ```bash
//! # Run with default config
//! cargo run
//!
//! # Run with custom config
//! cargo run -- --config my_config.toml
//! ```

mod config;
mod error;
mod indicator;
mod logger;
mod models;
mod orderbook;
mod portfolio;
mod strategy;
mod websocket;

use config::EngineConfig;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

// ==== Constants ====
const DEFAULT_CONFIG_PATH: &str = "config.toml";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ==== Load Configuration ====
    let config = EngineConfig::create_default_if_missing(DEFAULT_CONFIG_PATH)?;

    // ==== Initialize Logging ====
    let log_level = match config.logging.log_level.to_lowercase().as_str() {
        "trace" => Level::TRACE,
        "debug" => Level::DEBUG,
        "warn" => Level::WARN,
        "error" => Level::ERROR,
        _ => Level::INFO,
    };

    let subscriber = FmtSubscriber::builder()
        .with_max_level(log_level)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    // ==== Print Banner ====
    print_banner();

    info!("🚀 Starting High-Frequency Async Trading Engine");
    info!("📁 Config loaded from: {}", DEFAULT_CONFIG_PATH);
    info!("📊 Symbol: {}", config.websocket.symbol.to_uppercase());
    info!("📈 Strategies: {}", config.strategies.len());

    if config.logging.csv_enabled {
        info!("📝 CSV logging enabled: {}", config.logging.csv_path);
    }

    // ==== Start WebSocket Connection ====
    if config.websocket.enable_orderbook {
        info!("📊 Order book reconstruction enabled");
        websocket::connect_and_stream_with_orderbook(&config).await?;
    } else {
        let ws_url = config.websocket.trade_stream_url();
        info!("🔌 Connecting to: {}", ws_url);
        websocket::connect_and_stream_with_config(&ws_url, &config).await?;
    }

    Ok(())
}

/// Prints the startup banner.
fn print_banner() {
    println!();
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║     HIGH-FREQUENCY ASYNC TRADING ENGINE                      ║");
    println!("║     Bollinger Bands Multi-Strategy Comparison                ║");
    println!("╠══════════════════════════════════════════════════════════════╣");
    println!("║  • Real-time WebSocket market data                           ║");
    println!("║  • Order book reconstruction with mid-price/spread           ║");
    println!("║  • Multiple configurable Bollinger strategies                ║");
    println!("║  • Virtual portfolio with P&L tracking                       ║");
    println!("║  • CSV trade logging                                         ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
}
