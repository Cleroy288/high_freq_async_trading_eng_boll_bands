//! Error types for the trading engine
//!
//! Provides a unified error handling system using thiserror.

use thiserror::Error;

// ==== Error Enum ====
/// Unified error type for the trading engine.
/// Covers WebSocket, parsing, and trading-related errors.
#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum TradingError {
    /// WebSocket connection or communication error
    #[error("WebSocket error: {0}")]
    WebSocketError(#[from] tokio_tungstenite::tungstenite::Error),

    /// JSON parsing error
    #[error("JSON parse error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// Invalid market data received
    #[error("Invalid market data: {0}")]
    InvalidData(String),

    /// Trading strategy error
    #[error("Strategy error: {0}")]
    StrategyError(String),

    /// Portfolio operation error
    #[error("Portfolio error: {0}")]
    PortfolioError(String),

    /// I/O error (file operations)
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
}

// ==== Result Type Alias ====
/// Convenience Result type for the trading engine
pub type Result<T> = std::result::Result<T, TradingError>;
