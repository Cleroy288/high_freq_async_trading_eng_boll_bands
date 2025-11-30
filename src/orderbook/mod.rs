//! Order Book Module
//!
//! Maintains a local order book reconstructed from Binance depth stream.
//! Provides efficient price level management using BTreeMap.

use std::collections::BTreeMap;

// == Price Level ==
/// Represents a single price level in the order book.
#[derive(Debug, Clone, Copy)]
pub struct PriceLevel {
    pub price: f64,
    pub quantity: f64,
}

// == Order Book Side ==
/// Represents one side of the order book (bids or asks).
#[derive(Debug, Clone)]
pub struct OrderBookSide {
    /// Price levels: price -> quantity
    levels: BTreeMap<i64, f64>,
    /// Price precision multiplier (e.g., 100 for 2 decimal places)
    precision: i64,
    /// Is this the bid side (descending order)?
    is_bid: bool,
}

impl OrderBookSide {
    // == Constructor ==
    pub fn new(is_bid: bool, precision: u32) -> Self {
        Self {
            levels: BTreeMap::new(),
            precision: 10_i64.pow(precision),
            is_bid,
        }
    }

    // == Price to Key ==
    /// Converts f64 price to integer key for BTreeMap.
    fn price_to_key(&self, price: f64) -> i64 {
        (price * self.precision as f64) as i64
    }

    // == Key to Price ==
    /// Converts integer key back to f64 price.
    fn key_to_price(&self, key: i64) -> f64 {
        key as f64 / self.precision as f64
    }

    // == Update Level ==
    /// Updates a price level. Removes if quantity is 0.
    pub fn update(&mut self, price: f64, quantity: f64) {
        let key = self.price_to_key(price);
        if quantity <= 0.0 {
            self.levels.remove(&key);
        } else {
            self.levels.insert(key, quantity);
        }
    }

    // == Best Price ==
    /// Returns the best price level (highest bid or lowest ask).
    pub fn best(&self) -> Option<PriceLevel> {
        if self.is_bid {
            // Bids: highest price is best
            self.levels.iter().next_back().map(|(&key, &qty)| PriceLevel {
                price: self.key_to_price(key),
                quantity: qty,
            })
        } else {
            // Asks: lowest price is best
            self.levels.iter().next().map(|(&key, &qty)| PriceLevel {
                price: self.key_to_price(key),
                quantity: qty,
            })
        }
    }

    // == Top N Levels ==
    /// Returns the top N price levels.
    pub fn top_levels(&self, n: usize) -> Vec<PriceLevel> {
        if self.is_bid {
            self.levels
                .iter()
                .rev()
                .take(n)
                .map(|(&key, &qty)| PriceLevel {
                    price: self.key_to_price(key),
                    quantity: qty,
                })
                .collect()
        } else {
            self.levels
                .iter()
                .take(n)
                .map(|(&key, &qty)| PriceLevel {
                    price: self.key_to_price(key),
                    quantity: qty,
                })
                .collect()
        }
    }

    // == Total Depth ==
    /// Returns total quantity across top N levels.
    pub fn total_depth(&self, levels: usize) -> f64 {
        self.top_levels(levels).iter().map(|l| l.quantity).sum()
    }

    // == Level Count ==
    /// Returns the number of price levels.
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.levels.len()
    }

    // == Is Empty ==
    pub fn is_empty(&self) -> bool {
        self.levels.is_empty()
    }

    // == Clear ==
    /// Clears all price levels.
    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.levels.clear();
    }
}

// == Order Book ==
/// Local order book with bid and ask sides.
#[derive(Debug)]
pub struct OrderBook {
    /// Symbol (e.g., "BTCUSDT")
    symbol: String,
    /// Bid side (buy orders)
    bids: OrderBookSide,
    /// Ask side (sell orders)
    asks: OrderBookSide,
    /// Last update ID from exchange
    last_update_id: u64,
    /// Sequence number for tracking updates
    sequence: u64,
}

impl OrderBook {
    // == Constructor ==
    /// Creates a new order book for the given symbol.
    pub fn new(symbol: &str) -> Self {
        Self {
            symbol: symbol.to_uppercase(),
            bids: OrderBookSide::new(true, 2),  // 2 decimal precision
            asks: OrderBookSide::new(false, 2),
            last_update_id: 0,
            sequence: 0,
        }
    }

    // == With Precision ==
    /// Creates order book with custom price precision.
    #[allow(dead_code)]
    pub fn with_precision(symbol: &str, precision: u32) -> Self {
        Self {
            symbol: symbol.to_uppercase(),
            bids: OrderBookSide::new(true, precision),
            asks: OrderBookSide::new(false, precision),
            last_update_id: 0,
            sequence: 0,
        }
    }

    // == Symbol ==
    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    // == Last Update ID ==
    #[allow(dead_code)]
    pub fn last_update_id(&self) -> u64 {
        self.last_update_id
    }

    // == Update Bid ==
    /// Updates a bid price level.
    #[allow(dead_code)]
    pub fn update_bid(&mut self, price: f64, quantity: f64) {
        self.bids.update(price, quantity);
        self.sequence += 1;
    }

    // == Update Ask ==
    /// Updates an ask price level.
    #[allow(dead_code)]
    pub fn update_ask(&mut self, price: f64, quantity: f64) {
        self.asks.update(price, quantity);
        self.sequence += 1;
    }

    // == Apply Depth Update ==
    /// Applies a batch of bid/ask updates.
    pub fn apply_update(
        &mut self,
        bids: &[(f64, f64)],
        asks: &[(f64, f64)],
        update_id: u64,
    ) {
        // Only apply if this is a newer update
        if update_id <= self.last_update_id {
            return;
        }

        for &(price, qty) in bids {
            self.bids.update(price, qty);
        }
        for &(price, qty) in asks {
            self.asks.update(price, qty);
        }

        self.last_update_id = update_id;
        self.sequence += 1;
    }

    // == Best Bid ==
    /// Returns the best bid (highest buy price).
    pub fn best_bid(&self) -> Option<PriceLevel> {
        self.bids.best()
    }

    // == Best Ask ==
    /// Returns the best ask (lowest sell price).
    pub fn best_ask(&self) -> Option<PriceLevel> {
        self.asks.best()
    }

    // == Mid Price ==
    /// Returns the mid-price: (best_bid + best_ask) / 2.
    pub fn mid_price(&self) -> Option<f64> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some((bid.price + ask.price) / 2.0),
            _ => None,
        }
    }

    // == Spread ==
    /// Returns the bid-ask spread.
    pub fn spread(&self) -> Option<f64> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some(ask.price - bid.price),
            _ => None,
        }
    }

    // == Spread Percentage ==
    /// Returns spread as percentage of mid-price.
    #[allow(dead_code)]
    pub fn spread_pct(&self) -> Option<f64> {
        match (self.spread(), self.mid_price()) {
            (Some(spread), Some(mid)) if mid > 0.0 => Some((spread / mid) * 100.0),
            _ => None,
        }
    }

    // == Bid Depth ==
    /// Returns total bid quantity across top N levels.
    pub fn bid_depth(&self, levels: usize) -> f64 {
        self.bids.total_depth(levels)
    }

    // == Ask Depth ==
    /// Returns total ask quantity across top N levels.
    pub fn ask_depth(&self, levels: usize) -> f64 {
        self.asks.total_depth(levels)
    }

    // == Imbalance ==
    /// Returns order book imbalance: (bid_depth - ask_depth) / (bid_depth + ask_depth).
    /// Positive = more buying pressure, Negative = more selling pressure.
    pub fn imbalance(&self, levels: usize) -> f64 {
        let bid_vol = self.bid_depth(levels);
        let ask_vol = self.ask_depth(levels);
        let total = bid_vol + ask_vol;

        if total == 0.0 {
            0.0
        } else {
            (bid_vol - ask_vol) / total
        }
    }

    // == Top Bids ==
    /// Returns top N bid levels.
    pub fn top_bids(&self, n: usize) -> Vec<PriceLevel> {
        self.bids.top_levels(n)
    }

    // == Top Asks ==
    /// Returns top N ask levels.
    pub fn top_asks(&self, n: usize) -> Vec<PriceLevel> {
        self.asks.top_levels(n)
    }

    // == Is Valid ==
    /// Returns true if order book has both bids and asks.
    pub fn is_valid(&self) -> bool {
        !self.bids.is_empty() && !self.asks.is_empty()
    }

    // == Clear ==
    /// Clears the order book.
    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.bids.clear();
        self.asks.clear();
        self.last_update_id = 0;
    }

    // == Summary ==
    /// Returns a summary string.
    pub fn summary(&self) -> String {
        let mid = self.mid_price().unwrap_or(0.0);
        let spread = self.spread().unwrap_or(0.0);
        let imb = self.imbalance(5);

        format!(
            "[{}] Mid: ${:.2} | Spread: ${:.2} | Imbalance: {:.2}%",
            self.symbol,
            mid,
            spread,
            imb * 100.0
        )
    }
}

// == Unit Tests ==
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_orderbook_new() {
        let ob = OrderBook::new("BTCUSDT");
        assert_eq!(ob.symbol(), "BTCUSDT");
        assert!(ob.best_bid().is_none());
        assert!(ob.best_ask().is_none());
    }

    #[test]
    fn test_orderbook_update_bid() {
        let mut ob = OrderBook::new("BTCUSDT");
        ob.update_bid(100.0, 1.5);
        ob.update_bid(99.0, 2.0);

        let best = ob.best_bid().unwrap();
        assert!((best.price - 100.0).abs() < 0.01);
        assert!((best.quantity - 1.5).abs() < 0.01);
    }

    #[test]
    fn test_orderbook_update_ask() {
        let mut ob = OrderBook::new("BTCUSDT");
        ob.update_ask(101.0, 1.0);
        ob.update_ask(102.0, 2.0);

        let best = ob.best_ask().unwrap();
        assert!((best.price - 101.0).abs() < 0.01);
        assert!((best.quantity - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_orderbook_mid_price() {
        let mut ob = OrderBook::new("BTCUSDT");
        ob.update_bid(100.0, 1.0);
        ob.update_ask(102.0, 1.0);

        let mid = ob.mid_price().unwrap();
        assert!((mid - 101.0).abs() < 0.01);
    }

    #[test]
    fn test_orderbook_spread() {
        let mut ob = OrderBook::new("BTCUSDT");
        ob.update_bid(100.0, 1.0);
        ob.update_ask(102.0, 1.0);

        let spread = ob.spread().unwrap();
        assert!((spread - 2.0).abs() < 0.01);
    }

    #[test]
    fn test_orderbook_imbalance() {
        let mut ob = OrderBook::new("BTCUSDT");
        
        // More bids than asks -> positive imbalance
        ob.update_bid(100.0, 10.0);
        ob.update_ask(101.0, 5.0);

        let imb = ob.imbalance(5);
        assert!(imb > 0.0);  // Positive = buying pressure

        // Equal -> zero imbalance
        ob.update_ask(101.0, 10.0);
        let imb2 = ob.imbalance(5);
        assert!((imb2 - 0.0).abs() < 0.01);
    }

    #[test]
    fn test_orderbook_remove_level() {
        let mut ob = OrderBook::new("BTCUSDT");
        ob.update_bid(100.0, 1.0);
        ob.update_bid(100.0, 0.0);  // Remove

        assert!(ob.best_bid().is_none());
    }

    #[test]
    fn test_orderbook_apply_update() {
        let mut ob = OrderBook::new("BTCUSDT");
        
        let bids = vec![(100.0, 1.0), (99.0, 2.0)];
        let asks = vec![(101.0, 1.5), (102.0, 2.5)];
        
        ob.apply_update(&bids, &asks, 1);

        assert!((ob.best_bid().unwrap().price - 100.0).abs() < 0.01);
        assert!((ob.best_ask().unwrap().price - 101.0).abs() < 0.01);
        assert_eq!(ob.last_update_id(), 1);
    }

    #[test]
    fn test_orderbook_top_levels() {
        let mut ob = OrderBook::new("BTCUSDT");
        ob.update_bid(100.0, 1.0);
        ob.update_bid(99.0, 2.0);
        ob.update_bid(98.0, 3.0);

        let top = ob.top_bids(2);
        assert_eq!(top.len(), 2);
        assert!((top[0].price - 100.0).abs() < 0.01);  // Best first
        assert!((top[1].price - 99.0).abs() < 0.01);
    }

    #[test]
    fn test_orderbook_depth() {
        let mut ob = OrderBook::new("BTCUSDT");
        ob.update_bid(100.0, 1.0);
        ob.update_bid(99.0, 2.0);
        ob.update_bid(98.0, 3.0);

        let depth = ob.bid_depth(2);
        assert!((depth - 3.0).abs() < 0.01);  // 1.0 + 2.0
    }
}
