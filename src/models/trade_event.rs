//! Trade event models for Binance WebSocket feed
//!
//! Parses real-time trade data from Binance's WebSocket API.
//! Reference: https://binance-docs.github.io/apidocs/spot/en/#trade-streams

use serde::{Deserialize, Serialize};

// ==== Binance Trade Event ====
/// Represents a single trade event from Binance WebSocket.
///
/// Example JSON from Binance:
/// ```json
/// {
///   "e": "trade",
///   "E": 1672515782136,
///   "s": "BTCUSDT",
///   "t": 12345,
///   "p": "43250.00",
///   "q": "0.001",
///   "T": 1672515782136,
///   "m": true
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinanceTradeEvent {
    /// Event type (always "trade")
    #[serde(rename = "e")]
    pub event_type: String,

    /// Event timestamp (milliseconds)
    #[serde(rename = "E")]
    pub event_time: u64,

    /// Trading symbol (e.g., "BTCUSDT")
    #[serde(rename = "s")]
    pub symbol: String,

    /// Trade ID
    #[serde(rename = "t")]
    pub trade_id: u64,

    /// Price as string (to preserve precision)
    #[serde(rename = "p")]
    pub price: String,

    /// Quantity as string
    #[serde(rename = "q")]
    pub quantity: String,

    /// Buyer order ID (optional - not always present)
    #[serde(rename = "b", default)]
    pub buyer_order_id: Option<u64>,

    /// Seller order ID (optional - not always present)
    #[serde(rename = "a", default)]
    pub seller_order_id: Option<u64>,

    /// Trade timestamp (milliseconds)
    #[serde(rename = "T")]
    pub trade_time: u64,

    /// Is the buyer the market maker?
    #[serde(rename = "m")]
    pub is_buyer_maker: bool,

    /// Ignore (legacy field, optional)
    #[serde(rename = "M", default)]
    pub ignore: Option<bool>,
}

impl BinanceTradeEvent {
    // ==== Price Parsing ====
    /// Parses the price string to f64.
    /// Returns 0.0 if parsing fails (should not happen with valid data).
    pub fn price_f64(&self) -> f64 {
        self.price.parse().unwrap_or(0.0)
    }

    // ==== Quantity Parsing ====
    /// Parses the quantity string to f64.
    #[allow(dead_code)]
    pub fn quantity_f64(&self) -> f64 {
        self.quantity.parse().unwrap_or(0.0)
    }
}

// ==== Parsed Trade ====
/// A simplified, parsed trade event for internal use.
/// Contains only the fields needed for trading logic.
#[derive(Debug, Clone)]
pub struct ParsedTrade {
    /// Price as f64
    pub price: f64,
    /// Timestamp in milliseconds
    pub timestamp_ms: u64,
}

impl From<BinanceTradeEvent> for ParsedTrade {
    // ==== Conversion from Binance Event ====
    /// Converts a raw Binance trade event to a parsed trade.
    fn from(event: BinanceTradeEvent) -> Self {
        Self {
            price: event.price_f64(),
            timestamp_ms: event.trade_time,
        }
    }
}

// ==== Unit Tests ====
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_binance_trade_event() {
        let json = r#"{
            "e": "trade",
            "E": 1672515782136,
            "s": "BTCUSDT",
            "t": 12345,
            "p": "43250.50",
            "q": "0.001",
            "b": 88,
            "a": 50,
            "T": 1672515782136,
            "m": true,
            "M": true
        }"#;

        let event: BinanceTradeEvent = serde_json::from_str(json).unwrap();

        assert_eq!(event.event_type, "trade");
        assert_eq!(event.symbol, "BTCUSDT");
        assert_eq!(event.trade_id, 12345);
        assert!((event.price_f64() - 43250.50).abs() < 0.01);
        assert!((event.quantity_f64() - 0.001).abs() < 0.0001);
        assert!(event.is_buyer_maker);
    }

    #[test]
    fn test_parse_binance_trade_event_minimal() {
        // Test with minimal fields (no b, a, M)
        let json = r#"{
            "e": "trade",
            "E": 1672515782136,
            "s": "BTCUSDT",
            "t": 12345,
            "p": "43250.50",
            "q": "0.001",
            "T": 1672515782136,
            "m": true
        }"#;

        let event: BinanceTradeEvent = serde_json::from_str(json).unwrap();

        assert_eq!(event.event_type, "trade");
        assert_eq!(event.symbol, "BTCUSDT");
        assert!(event.buyer_order_id.is_none());
        assert!(event.seller_order_id.is_none());
    }

    #[test]
    fn test_parsed_trade_conversion() {
        let event = BinanceTradeEvent {
            event_type: "trade".to_string(),
            event_time: 1672515782136,
            symbol: "BTCUSDT".to_string(),
            trade_id: 12345,
            price: "43250.50".to_string(),
            quantity: "0.001".to_string(),
            buyer_order_id: Some(88),
            seller_order_id: Some(50),
            trade_time: 1672515782136,
            is_buyer_maker: true,
            ignore: Some(true),
        };

        let parsed: ParsedTrade = event.into();

        assert!((parsed.price - 43250.50).abs() < 0.01);
        assert_eq!(parsed.timestamp_ms, 1672515782136);
    }
}
