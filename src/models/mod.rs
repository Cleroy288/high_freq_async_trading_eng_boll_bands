//! Data models for the trading engine
//!
//! Contains all data structures for market events, trades, and configuration.
//! Supports both trade events and order book depth updates.

mod trade_event;
mod depth_event;

pub use trade_event::*;
pub use depth_event::*;
