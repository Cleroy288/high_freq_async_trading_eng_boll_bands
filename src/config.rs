//! Configuration module
//!
//! Provides runtime configuration for the trading engine via TOML files or environment variables.

use serde::{Deserialize, Serialize};
use std::path::Path;

// ==== Engine Configuration ====
/// Main configuration for the trading engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    /// WebSocket configuration
    pub websocket: WebSocketConfig,
    /// Strategy configurations
    pub strategies: Vec<StrategyParams>,
    /// Logging configuration
    pub logging: LoggingConfig,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            websocket: WebSocketConfig::default(),
            strategies: vec![
                StrategyParams::conservative(),
                StrategyParams::moderate(),
                StrategyParams::aggressive(),
            ],
            logging: LoggingConfig::default(),
        }
    }
}

// ==== WebSocket Configuration ====
/// WebSocket connection settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketConfig {
    /// WebSocket URL
    pub url: String,
    /// Trading pair symbol
    pub symbol: String,
    /// Enable order book reconstruction
    pub enable_orderbook: bool,
    /// Depth update frequency (100ms, 1000ms)
    pub depth_frequency: String,
    /// Reconnect on disconnect
    pub auto_reconnect: bool,
    /// Max reconnect attempts
    pub max_reconnect_attempts: u32,
}

impl Default for WebSocketConfig {
    fn default() -> Self {
        Self {
            url: "wss://stream.binance.com:9443".to_string(),
            symbol: "btcusdt".to_string(),
            enable_orderbook: true,
            depth_frequency: "100ms".to_string(),
            auto_reconnect: true,
            max_reconnect_attempts: 5,
        }
    }
}

impl WebSocketConfig {
    /// Returns the full WebSocket URL for the trade stream.
    pub fn trade_stream_url(&self) -> String {
        format!("{}/ws/{}@trade", self.url, self.symbol.to_lowercase())
    }

    /// Returns the combined stream URL for trade + depth.
    pub fn combined_stream_url(&self) -> String {
        let symbol = self.symbol.to_lowercase();
        format!(
            "{}/stream?streams={}@trade/{}@depth@{}",
            self.url, symbol, symbol, self.depth_frequency
        )
    }
}

// ==== Strategy Parameters ====
/// Parameters for a single Bollinger strategy instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyParams {
    /// Strategy name/identifier
    pub name: String,
    /// Initial cash budget
    pub initial_cash: f64,
    /// Trade size per order
    pub trade_size: f64,
    /// Bollinger window size (N)
    pub window_size: usize,
    /// Standard deviation multiplier (K)
    pub num_std_dev: f64,
    /// Enable this strategy
    pub enabled: bool,
}

impl StrategyParams {
    /// Creates a new strategy configuration.
    pub fn new(
        name: &str,
        initial_cash: f64,
        trade_size: f64,
        window_size: usize,
        num_std_dev: f64,
    ) -> Self {
        Self {
            name: name.to_string(),
            initial_cash,
            trade_size,
            window_size,
            num_std_dev,
            enabled: true,
        }
    }

    /// Conservative preset: wider bands, smaller trades.
    pub fn conservative() -> Self {
        Self::new("conservative", 100_000.0, 0.5, 30, 2.5)
    }

    /// Moderate preset: standard parameters.
    pub fn moderate() -> Self {
        Self::new("moderate", 100_000.0, 1.0, 20, 2.0)
    }

    /// Aggressive preset: tighter bands, larger trades.
    pub fn aggressive() -> Self {
        Self::new("aggressive", 100_000.0, 2.0, 10, 1.5)
    }
}

// ==== Logging Configuration ====
/// Logging and output settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Enable CSV trade logging
    pub csv_enabled: bool,
    /// CSV output file path
    pub csv_path: String,
    /// Print interval (every N ticks)
    pub print_interval: u64,
    /// Log level (trace, debug, info, warn, error)
    pub log_level: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            csv_enabled: true,
            csv_path: "trades.csv".to_string(),
            print_interval: 100,
            log_level: "info".to_string(),
        }
    }
}

impl EngineConfig {
    /// Loads configuration from a TOML file.
    pub fn from_file<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: EngineConfig = toml::from_str(&content)?;
        Ok(config)
    }

    /// Saves configuration to a TOML file.
    pub fn to_file<P: AsRef<Path>>(&self, path: P) -> anyhow::Result<()> {
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Creates a default config file if it doesn't exist.
    pub fn create_default_if_missing<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let path = path.as_ref();
        if path.exists() {
            Self::from_file(path)
        } else {
            let config = Self::default();
            config.to_file(path)?;
            Ok(config)
        }
    }
}

// ==== Unit Tests ====
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = EngineConfig::default();
        assert_eq!(config.strategies.len(), 3);
        assert!(config.logging.csv_enabled);
    }

    #[test]
    fn test_websocket_url() {
        let ws_config = WebSocketConfig::default();
        let url = ws_config.trade_stream_url();
        assert!(url.contains("btcusdt@trade"));
    }

    #[test]
    fn test_strategy_presets() {
        let conservative = StrategyParams::conservative();
        let moderate = StrategyParams::moderate();
        let aggressive = StrategyParams::aggressive();

        assert_eq!(conservative.window_size, 30);
        assert_eq!(moderate.window_size, 20);
        assert_eq!(aggressive.window_size, 10);
    }
}
