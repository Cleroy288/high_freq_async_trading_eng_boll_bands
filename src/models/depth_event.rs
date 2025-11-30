//! Depth Event Models
//!
//! Handles Binance WebSocket depth stream events for order book reconstruction.
//! Reference: https://binance-docs.github.io/apidocs/spot/en/#diff-depth-stream

use serde::{Deserialize, Serialize};

// == Binance Depth Update Event ==
/// Real-time order book depth update from Binance WebSocket.
///
/// Example JSON:
/// ```json
/// {
///   "e": "depthUpdate",
///   "E": 1672515782136,
///   "s": "BTCUSDT",
///   "U": 157,
///   "u": 160,
///   "b": [["43250.00", "0.50"], ["43249.00", "0.00"]],
///   "a": [["43251.00", "1.20"], ["43252.00", "0.75"]]
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinanceDepthUpdate {
    /// Event type (always "depthUpdate")
    #[serde(rename = "e")]
    pub event_type: String,

    /// Event timestamp (milliseconds)
    #[serde(rename = "E")]
    pub event_time: u64,

    /// Trading symbol (e.g., "BTCUSDT")
    #[serde(rename = "s")]
    pub symbol: String,

    /// First update ID in this event
    #[serde(rename = "U")]
    pub first_update_id: u64,

    /// Final update ID in this event
    #[serde(rename = "u")]
    pub final_update_id: u64,

    /// Bid updates [price, quantity] - quantity 0 = remove level
    #[serde(rename = "b")]
    pub bids: Vec<(String, String)>,

    /// Ask updates [price, quantity] - quantity 0 = remove level
    #[serde(rename = "a")]
    pub asks: Vec<(String, String)>,
}

// == Parsed Depth Update ==
/// Processed depth update with parsed price/quantity values.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ParsedDepthUpdate {
    /// Symbol
    pub symbol: String,
    /// Update sequence ID
    pub update_id: u64,
    /// Timestamp in milliseconds
    pub timestamp_ms: u64,
    /// Bid updates (price, quantity)
    pub bids: Vec<(f64, f64)>,
    /// Ask updates (price, quantity)
    pub asks: Vec<(f64, f64)>,
}

impl BinanceDepthUpdate {
    // == Validation ==
    /// Validates the depth event structure.
    #[allow(dead_code)]
    pub fn is_valid(&self) -> bool {
        self.event_type == "depthUpdate"
            && self.final_update_id >= self.first_update_id
            && !self.symbol.is_empty()
    }

    // == Parse Bids ==
    /// Parses string price/quantity pairs to f64 values.
    pub fn parse_bids(&self) -> Vec<(f64, f64)> {
        self.bids
            .iter()
            .filter_map(|(price_str, qty_str)| {
                let price = price_str.parse::<f64>().ok()?;
                let qty = qty_str.parse::<f64>().ok()?;
                Some((price, qty))
            })
            .collect()
    }

    // == Parse Asks ==
    /// Parses ask levels to f64 values.
    pub fn parse_asks(&self) -> Vec<(f64, f64)> {
        self.asks
            .iter()
            .filter_map(|(price_str, qty_str)| {
                let price = price_str.parse::<f64>().ok()?;
                let qty = qty_str.parse::<f64>().ok()?;
                Some((price, qty))
            })
            .collect()
    }
}

impl From<BinanceDepthUpdate> for ParsedDepthUpdate {
    fn from(event: BinanceDepthUpdate) -> Self {
        let bids = event.parse_bids();
        let asks = event.parse_asks();
        Self {
            symbol: event.symbol,
            update_id: event.final_update_id,
            timestamp_ms: event.event_time,
            bids,
            asks,
        }
    }
}

// == Combined Stream Event ==
/// Wrapper for combined WebSocket stream events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombinedStreamEvent {
    /// Stream name (e.g., "btcusdt@trade", "btcusdt@depth")
    pub stream: String,
    /// Raw event data
    pub data: serde_json::Value,
}

// == Stream Event Type ==
/// Enumeration of supported stream event types.
#[derive(Debug, Clone, PartialEq)]
pub enum StreamEventType {
    Trade,
    Depth,
    Unknown(String),
}

impl CombinedStreamEvent {
    // == Event Type Detection ==
    /// Determines the type of stream event.
    pub fn event_type(&self) -> StreamEventType {
        if self.stream.contains("@trade") {
            StreamEventType::Trade
        } else if self.stream.contains("@depth") {
            StreamEventType::Depth
        } else {
            StreamEventType::Unknown(self.stream.clone())
        }
    }
}

// == Unit Tests ==
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_depth_update() {
        let json = r#"{
            "e": "depthUpdate",
            "E": 1672515782136,
            "s": "BTCUSDT",
            "U": 157,
            "u": 160,
            "b": [["43250.00", "1.5"], ["43249.00", "2.0"]],
            "a": [["43251.00", "1.0"], ["43252.00", "0.5"]]
        }"#;

        let event: BinanceDepthUpdate = serde_json::from_str(json).unwrap();

        assert_eq!(event.event_type, "depthUpdate");
        assert_eq!(event.symbol, "BTCUSDT");
        assert_eq!(event.first_update_id, 157);
        assert_eq!(event.final_update_id, 160);
        assert_eq!(event.bids.len(), 2);
        assert_eq!(event.asks.len(), 2);
    }

    #[test]
    fn test_parse_bids_asks() {
        let event = BinanceDepthUpdate {
            event_type: "depthUpdate".to_string(),
            event_time: 1672515782136,
            symbol: "BTCUSDT".to_string(),
            first_update_id: 157,
            final_update_id: 160,
            bids: vec![("43250.00".to_string(), "1.5".to_string())],
            asks: vec![("43251.00".to_string(), "1.0".to_string())],
        };

        let bids = event.parse_bids();
        let asks = event.parse_asks();

        assert_eq!(bids.len(), 1);
        assert!((bids[0].0 - 43250.0).abs() < 0.01);
        assert!((bids[0].1 - 1.5).abs() < 0.01);

        assert_eq!(asks.len(), 1);
        assert!((asks[0].0 - 43251.0).abs() < 0.01);
    }

    #[test]
    fn test_combined_stream_event_type() {
        let trade_event = CombinedStreamEvent {
            stream: "btcusdt@trade".to_string(),
            data: serde_json::Value::Null,
        };
        assert_eq!(trade_event.event_type(), StreamEventType::Trade);

        let depth_event = CombinedStreamEvent {
            stream: "btcusdt@depth@100ms".to_string(),
            data: serde_json::Value::Null,
        };
        assert_eq!(depth_event.event_type(), StreamEventType::Depth);
    }

    #[test]
    fn test_parsed_depth_update_conversion() {
        let event = BinanceDepthUpdate {
            event_type: "depthUpdate".to_string(),
            event_time: 1672515782136,
            symbol: "BTCUSDT".to_string(),
            first_update_id: 157,
            final_update_id: 160,
            bids: vec![("43250.00".to_string(), "0.50".to_string())],
            asks: vec![("43251.00".to_string(), "1.20".to_string())],
        };

        let parsed: ParsedDepthUpdate = event.into();

        assert_eq!(parsed.symbol, "BTCUSDT");
        assert_eq!(parsed.update_id, 160);
        assert_eq!(parsed.bids.len(), 1);
        assert_eq!(parsed.asks.len(), 1);
    }
}
