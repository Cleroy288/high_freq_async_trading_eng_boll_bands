//! Portfolio module
//!
//! Manages virtual trading portfolio with cash, holdings, and P&L tracking.

use serde::{Deserialize, Serialize};

// ==== Trade Side ====
/// Represents the side of a trade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeSide {
    Buy,
    Sell,
}

// ==== Trade Record ====
/// Record of an executed trade.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRecord {
    /// Trade side (Buy/Sell)
    pub side: TradeSide,
    /// Price at execution
    pub price: f64,
    /// Quantity traded
    pub quantity: f64,
    /// Timestamp (milliseconds)
    pub timestamp_ms: u64,
    /// Realized P&L for this trade (only for sells)
    pub realized_pnl: f64,
}

// ==== Portfolio Configuration ====
/// Configuration for a portfolio instance.
#[derive(Debug, Clone)]
pub struct PortfolioConfig {
    /// Name/identifier for this portfolio
    pub name: String,
    /// Starting cash balance
    pub initial_cash: f64,
    /// Trade size (units per trade)
    pub trade_size: f64,
}

impl Default for PortfolioConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            initial_cash: 100_000.0,
            trade_size: 1.0,
        }
    }
}

impl PortfolioConfig {
    // ==== Constructor ====
    /// Creates a new portfolio configuration.
    pub fn new(name: &str, initial_cash: f64, trade_size: f64) -> Self {
        Self {
            name: name.to_string(),
            initial_cash,
            trade_size,
        }
    }
}

// ==== Portfolio ====
/// Virtual trading portfolio with P&L tracking.
#[derive(Debug)]
pub struct Portfolio {
    /// Configuration
    config: PortfolioConfig,
    /// Current cash balance
    cash: f64,
    /// Current holdings (units owned)
    holdings: f64,
    /// Average buy price (for P&L calculation)
    avg_buy_price: f64,
    /// Total realized P&L
    realized_pnl: f64,
    /// Trade history
    trades: Vec<TradeRecord>,
    /// Total number of buys
    total_buys: u64,
    /// Total number of sells
    total_sells: u64,
}

#[allow(dead_code)]
impl Portfolio {
    // ==== Constructor ====
    /// Creates a new portfolio with the given configuration.
    pub fn new(config: PortfolioConfig) -> Self {
        let initial_cash = config.initial_cash;
        Self {
            config,
            cash: initial_cash,
            holdings: 0.0,
            avg_buy_price: 0.0,
            realized_pnl: 0.0,
            trades: Vec::new(),
            total_buys: 0,
            total_sells: 0,
        }
    }

    // ==== Default Constructor ====
    /// Creates a portfolio with default configuration.
    pub fn with_defaults() -> Self {
        Self::new(PortfolioConfig::default())
    }

    // ==== Getters ====
    /// Returns the portfolio name.
    pub fn name(&self) -> &str {
        &self.config.name
    }

    /// Returns current cash balance.
    pub fn cash(&self) -> f64 {
        self.cash
    }

    /// Returns current holdings.
    pub fn holdings(&self) -> f64 {
        self.holdings
    }

    /// Returns realized P&L.
    pub fn realized_pnl(&self) -> f64 {
        self.realized_pnl
    }

    /// Returns trade size.
    pub fn trade_size(&self) -> f64 {
        self.config.trade_size
    }

    /// Returns total number of trades.
    pub fn total_trades(&self) -> usize {
        self.trades.len()
    }

    // ==== Unrealized P&L ====
    /// Calculates unrealized P&L at current market price.
    pub fn unrealized_pnl(&self, current_price: f64) -> f64 {
        if self.holdings <= 0.0 {
            return 0.0;
        }
        (current_price - self.avg_buy_price) * self.holdings
    }

    // ==== Total P&L ====
    /// Returns total P&L (realized + unrealized).
    pub fn total_pnl(&self, current_price: f64) -> f64 {
        self.realized_pnl + self.unrealized_pnl(current_price)
    }

    // ==== Portfolio Value ====
    /// Returns total portfolio value at current price.
    pub fn total_value(&self, current_price: f64) -> f64 {
        self.cash + (self.holdings * current_price)
    }

    // ==== Can Buy ====
    /// Checks if we can afford to buy at the given price.
    pub fn can_buy(&self, price: f64) -> bool {
        let cost = price * self.config.trade_size;
        self.cash >= cost
    }

    // ==== Can Sell ====
    /// Checks if we have holdings to sell.
    pub fn can_sell(&self) -> bool {
        self.holdings >= self.config.trade_size
    }

    // ==== Execute Buy ====
    /// Executes a buy order at the given price.
    /// Returns the trade record if successful.
    pub fn buy(&mut self, price: f64, timestamp_ms: u64) -> Option<TradeRecord> {
        if !self.can_buy(price) {
            return None;
        }

        let quantity = self.config.trade_size;
        let cost = price * quantity;

        // Update average buy price
        let total_cost = (self.avg_buy_price * self.holdings) + cost;
        self.holdings += quantity;
        self.avg_buy_price = total_cost / self.holdings;

        // Deduct cash
        self.cash -= cost;
        self.total_buys += 1;

        let record = TradeRecord {
            side: TradeSide::Buy,
            price,
            quantity,
            timestamp_ms,
            realized_pnl: 0.0,
        };

        self.trades.push(record.clone());
        Some(record)
    }

    // ==== Execute Sell ====
    /// Executes a sell order at the given price.
    /// Returns the trade record if successful.
    pub fn sell(&mut self, price: f64, timestamp_ms: u64) -> Option<TradeRecord> {
        if !self.can_sell() {
            return None;
        }

        let quantity = self.config.trade_size;
        let revenue = price * quantity;

        // Calculate realized P&L for this trade
        let cost_basis = self.avg_buy_price * quantity;
        let trade_pnl = revenue - cost_basis;

        // Update holdings
        self.holdings -= quantity;
        self.cash += revenue;
        self.realized_pnl += trade_pnl;
        self.total_sells += 1;

        // Reset avg_buy_price if no holdings left
        if self.holdings <= 0.0 {
            self.avg_buy_price = 0.0;
            self.holdings = 0.0;
        }

        let record = TradeRecord {
            side: TradeSide::Sell,
            price,
            quantity,
            timestamp_ms,
            realized_pnl: trade_pnl,
        };

        self.trades.push(record.clone());
        Some(record)
    }

    // ==== Summary ====
    /// Returns a summary string of the portfolio state.
    pub fn summary(&self, current_price: f64) -> String {
        format!(
            "[{}] Cash: ${:.2} | Holdings: {:.4} | Realized P&L: ${:.2} | Unrealized: ${:.2} | Total Value: ${:.2}",
            self.config.name,
            self.cash,
            self.holdings,
            self.realized_pnl,
            self.unrealized_pnl(current_price),
            self.total_value(current_price)
        )
    }
}

// ==== Unit Tests ====
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_portfolio_initial_state() {
        let config = PortfolioConfig::new("test", 10000.0, 0.1);
        let portfolio = Portfolio::new(config);

        assert_eq!(portfolio.name(), "test");
        assert!((portfolio.cash() - 10000.0).abs() < 0.01);
        assert!((portfolio.holdings() - 0.0).abs() < 0.001);
        assert!((portfolio.realized_pnl() - 0.0).abs() < 0.01);
    }

    #[test]
    fn test_portfolio_can_buy() {
        let config = PortfolioConfig::new("test", 1000.0, 1.0);
        let portfolio = Portfolio::new(config);

        assert!(portfolio.can_buy(500.0));  // Can afford
        assert!(portfolio.can_buy(1000.0)); // Exactly enough
        assert!(!portfolio.can_buy(1001.0)); // Too expensive
    }

    #[test]
    fn test_portfolio_buy() {
        let config = PortfolioConfig::new("test", 10000.0, 1.0);
        let mut portfolio = Portfolio::new(config);

        let trade = portfolio.buy(100.0, 1000).unwrap();

        assert_eq!(trade.side, TradeSide::Buy);
        assert!((trade.price - 100.0).abs() < 0.01);
        assert!((portfolio.cash() - 9900.0).abs() < 0.01);
        assert!((portfolio.holdings() - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_portfolio_sell() {
        let config = PortfolioConfig::new("test", 10000.0, 1.0);
        let mut portfolio = Portfolio::new(config);

        // Buy at 100
        portfolio.buy(100.0, 1000);
        
        // Sell at 110 (profit of 10)
        let trade = portfolio.sell(110.0, 2000).unwrap();

        assert_eq!(trade.side, TradeSide::Sell);
        assert!((trade.realized_pnl - 10.0).abs() < 0.01);
        assert!((portfolio.realized_pnl() - 10.0).abs() < 0.01);
        assert!((portfolio.holdings() - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_portfolio_cannot_sell_without_holdings() {
        let config = PortfolioConfig::new("test", 10000.0, 1.0);
        let mut portfolio = Portfolio::new(config);

        assert!(!portfolio.can_sell());
        assert!(portfolio.sell(100.0, 1000).is_none());
    }

    #[test]
    fn test_portfolio_unrealized_pnl() {
        let config = PortfolioConfig::new("test", 10000.0, 1.0);
        let mut portfolio = Portfolio::new(config);

        // Buy at 100
        portfolio.buy(100.0, 1000);

        // Price goes to 120 -> unrealized profit of 20
        assert!((portfolio.unrealized_pnl(120.0) - 20.0).abs() < 0.01);

        // Price goes to 80 -> unrealized loss of 20
        assert!((portfolio.unrealized_pnl(80.0) - (-20.0)).abs() < 0.01);
    }

    #[test]
    fn test_portfolio_multiple_buys_avg_price() {
        let config = PortfolioConfig::new("test", 10000.0, 1.0);
        let mut portfolio = Portfolio::new(config);

        // Buy 1 at 100
        portfolio.buy(100.0, 1000);
        // Buy 1 at 200
        portfolio.buy(200.0, 2000);

        // Average price should be 150
        assert!((portfolio.holdings() - 2.0).abs() < 0.001);
        
        // Sell at 150 -> no profit/loss
        let trade = portfolio.sell(150.0, 3000).unwrap();
        assert!((trade.realized_pnl - 0.0).abs() < 0.01);
    }

    #[test]
    fn test_portfolio_total_value() {
        let config = PortfolioConfig::new("test", 10000.0, 1.0);
        let mut portfolio = Portfolio::new(config);

        // Buy 1 at 100 -> cash = 9900, holdings = 1
        portfolio.buy(100.0, 1000);

        // At price 100: total value = 9900 + 100 = 10000
        assert!((portfolio.total_value(100.0) - 10000.0).abs() < 0.01);

        // At price 200: total value = 9900 + 200 = 10100
        assert!((portfolio.total_value(200.0) - 10100.0).abs() < 0.01);
    }
}
