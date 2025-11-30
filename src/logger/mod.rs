//! CSV Logger module
//!
//! Provides optional CSV logging for trade records and strategy performance.

use crate::portfolio::{TradeRecord, TradeSide};
use chrono::{DateTime, Utc};
use csv::Writer;
use std::fs::File;
use std::path::Path;

// ==== CSV Trade Logger ====
/// Logs trades to a CSV file for analysis.
pub struct CsvLogger {
    /// CSV writer
    writer: Writer<File>,
    /// Number of records written
    record_count: u64,
}

impl CsvLogger {
    // ==== Constructor ====
    /// Creates a new CSV logger at the specified path.
    /// Creates the file and writes headers.
    pub fn new<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let file = File::create(path)?;
        let mut writer = Writer::from_writer(file);

        // Write CSV headers
        writer.write_record([
            "timestamp",
            "strategy",
            "side",
            "price",
            "quantity",
            "cash_after",
            "holdings_after",
            "realized_pnl",
            "total_pnl",
        ])?;
        writer.flush()?;

        Ok(Self {
            writer,
            record_count: 0,
        })
    }

    // ==== Log Trade ====
    /// Logs a trade record to the CSV file.
    pub fn log_trade(
        &mut self,
        strategy_name: &str,
        trade: &TradeRecord,
        cash_after: f64,
        holdings_after: f64,
        total_pnl: f64,
    ) -> anyhow::Result<()> {
        let timestamp: DateTime<Utc> = DateTime::from_timestamp_millis(trade.timestamp_ms as i64)
            .unwrap_or_else(Utc::now);

        let side_str = match trade.side {
            TradeSide::Buy => "BUY",
            TradeSide::Sell => "SELL",
        };

        self.writer.write_record([
            timestamp.format("%Y-%m-%d %H:%M:%S%.3f").to_string(),
            strategy_name.to_string(),
            side_str.to_string(),
            format!("{:.2}", trade.price),
            format!("{:.6}", trade.quantity),
            format!("{:.2}", cash_after),
            format!("{:.6}", holdings_after),
            format!("{:.2}", trade.realized_pnl),
            format!("{:.2}", total_pnl),
        ])?;

        self.record_count += 1;

        // Flush every 10 records for durability
        if self.record_count % 10 == 0 {
            self.writer.flush()?;
        }

        Ok(())
    }

    // ==== Flush ====
    /// Flushes any buffered data to disk.
    pub fn flush(&mut self) -> anyhow::Result<()> {
        self.writer.flush()?;
        Ok(())
    }

    // ==== Record Count ====
    /// Returns the number of records written.
    pub fn record_count(&self) -> u64 {
        self.record_count
    }
}

// ==== Summary Logger ====
/// Logs periodic strategy summaries to CSV.
/// Reserved for future use - periodic snapshots of all strategies.
#[allow(dead_code)]
pub struct SummaryLogger {
    writer: Writer<File>,
}

#[allow(dead_code)]
impl SummaryLogger {
    /// Creates a new summary logger.
    pub fn new<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let file = File::create(path)?;
        let mut writer = Writer::from_writer(file);

        writer.write_record([
            "timestamp",
            "tick",
            "price",
            "strategy",
            "signal",
            "cash",
            "holdings",
            "realized_pnl",
            "unrealized_pnl",
            "total_value",
            "total_trades",
        ])?;
        writer.flush()?;

        Ok(Self { writer })
    }

    /// Logs a strategy state snapshot.
    pub fn log_state(
        &mut self,
        tick: u64,
        price: f64,
        strategy_name: &str,
        signal: &str,
        cash: f64,
        holdings: f64,
        realized_pnl: f64,
        unrealized_pnl: f64,
        total_value: f64,
        total_trades: usize,
    ) -> anyhow::Result<()> {
        let timestamp = Utc::now();

        self.writer.write_record([
            timestamp.format("%Y-%m-%d %H:%M:%S").to_string(),
            tick.to_string(),
            format!("{:.2}", price),
            strategy_name.to_string(),
            signal.to_string(),
            format!("{:.2}", cash),
            format!("{:.6}", holdings),
            format!("{:.2}", realized_pnl),
            format!("{:.2}", unrealized_pnl),
            format!("{:.2}", total_value),
            total_trades.to_string(),
        ])?;

        Ok(())
    }

    /// Flushes buffered data.
    pub fn flush(&mut self) -> anyhow::Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}

// ==== Unit Tests ====
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_csv_logger_creation() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test_trades.csv");

        let logger = CsvLogger::new(&path);
        assert!(logger.is_ok());
        assert!(path.exists());

        // Check headers were written
        let content = fs::read_to_string(&path).unwrap();
        assert!(content.contains("timestamp"));
        assert!(content.contains("strategy"));
        assert!(content.contains("side"));
    }

    #[test]
    fn test_csv_logger_write() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test_trades.csv");

        let mut logger = CsvLogger::new(&path).unwrap();

        let trade = TradeRecord {
            side: TradeSide::Buy,
            price: 43250.50,
            quantity: 1.0,
            timestamp_ms: 1672515782136,
            realized_pnl: 0.0,
        };

        let result = logger.log_trade("test", &trade, 56749.50, 1.0, 0.0);
        assert!(result.is_ok());
        assert_eq!(logger.record_count(), 1);

        logger.flush().unwrap();

        let content = fs::read_to_string(&path).unwrap();
        assert!(content.contains("BUY"));
        assert!(content.contains("43250.50"));
    }
}
