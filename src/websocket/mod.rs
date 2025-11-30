//! WebSocket module for connecting to Binance streams
//!
//! Handles real-time market data ingestion via WebSocket.
//! Supports both trade-only and combined trade+depth streams.
//! Integrates with multiple trading strategies and order book reconstruction.

use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use tracing::{debug, error, info, warn};

use crate::config::{EngineConfig, StrategyParams};
use crate::error::{Result, TradingError};
use crate::logger::CsvLogger;
use crate::models::{BinanceDepthUpdate, BinanceTradeEvent, CombinedStreamEvent, ParsedTrade, StreamEventType};
use crate::orderbook::OrderBook;
use crate::strategy::{BollingerStrategy, Signal, StrategyConfig};

// ==== WebSocket Connection with Config ====
/// Connects to Binance and runs strategies based on configuration.
pub async fn connect_and_stream_with_config(url: &str, config: &EngineConfig) -> Result<()> {
    info!("🔌 Connecting to WebSocket: {}", url);

    let (ws_stream, response) = connect_async(url).await?;

    info!("✅ WebSocket connected successfully");
    info!("   HTTP Status: {}", response.status());

    // ==== Initialize Strategies from Config ====
    let mut strategies: Vec<BollingerStrategy> = config
        .strategies
        .iter()
        .filter(|s| s.enabled)
        .map(|params| create_strategy_from_params(params))
        .collect();

    info!("\n📈 Initialized {} strategies:", strategies.len());
    for params in config.strategies.iter().filter(|s| s.enabled) {
        info!("   - {} (window: {}, std_dev: {:.1}, trade_size: {})", 
            params.name,
            params.window_size,
            params.num_std_dev,
            params.trade_size
        );
    }

    // ==== Initialize CSV Logger ====
    let mut csv_logger = if config.logging.csv_enabled {
        match CsvLogger::new(&config.logging.csv_path) {
            Ok(logger) => {
                info!("📝 CSV logger initialized: {}", config.logging.csv_path);
                Some(logger)
            }
            Err(e) => {
                warn!("⚠️  Failed to create CSV logger: {}", e);
                None
            }
        }
    } else {
        None
    };

    let (mut write, mut read) = ws_stream.split();

    let mut trade_count: u64 = 0;
    let mut last_price: f64 = 0.0;
    let print_interval = config.logging.print_interval;

    info!("\n📡 Listening for trade events...\n");
    println!("{}", "=".repeat(120));

    while let Some(message) = read.next().await {
        match message {
            Ok(msg) => {
                match msg {
                    Message::Text(text) => {
                        match process_trade_message(&text) {
                            Ok(trade) => {
                                trade_count += 1;
                                last_price = trade.price;

                                // ==== Process Each Strategy ====
                                for strategy in &mut strategies {
                                    if let Some(trade_record) = strategy.process_tick(
                                        trade.price,
                                        trade.timestamp_ms,
                                    ) {
                                        // Log executed trade
                                        log_strategy_trade(strategy, &trade_record, trade.price);

                                        // CSV logging
                                        if let Some(ref mut logger) = csv_logger {
                                            let total_pnl = strategy.portfolio().realized_pnl()
                                                + strategy.portfolio().unrealized_pnl(trade.price);
                                            
                                            if let Err(e) = logger.log_trade(
                                                strategy.name(),
                                                &trade_record,
                                                strategy.portfolio().cash(),
                                                strategy.portfolio().holdings(),
                                                total_pnl,
                                            ) {
                                                warn!("⚠️  CSV log error: {}", e);
                                            }
                                        }
                                    }
                                }

                                // ==== Periodic Summary ====
                                if trade_count % print_interval == 0 {
                                    print_strategy_comparison(&strategies, last_price, trade_count);
                                }
                            }
                            Err(e) => {
                                warn!("⚠️  Failed to parse trade: {}", e);
                            }
                        }
                    }
                    Message::Ping(data) => {
                        if let Err(e) = write.send(Message::Pong(data)).await {
                            error!("❌ Failed to send Pong: {}", e);
                        }
                    }
                    Message::Close(frame) => {
                        info!("🔴 WebSocket closed: {:?}", frame);
                        break;
                    }
                    _ => {}
                }
            }
            Err(e) => {
                error!("❌ WebSocket error: {}", e);
                return Err(TradingError::WebSocketError(e));
            }
        }
    }

    // ==== Final Summary ====
    println!("\n{}", "=".repeat(120));
    info!("📊 FINAL SESSION SUMMARY");
    println!("{}", "=".repeat(120));
    info!("Total ticks processed: {}", trade_count);
    info!("Last price: ${:.2}\n", last_price);

    print_strategy_comparison(&strategies, last_price, trade_count);

    // Flush CSV logger
    if let Some(ref mut logger) = csv_logger {
        if let Err(e) = logger.flush() {
            warn!("⚠️  Failed to flush CSV: {}", e);
        } else {
            info!("📝 CSV log saved: {} records", logger.record_count());
        }
    }

    Ok(())
}

// ==== Create Strategy from Params ====
fn create_strategy_from_params(params: &StrategyParams) -> BollingerStrategy {
    let config = StrategyConfig::new(
        &params.name,
        params.window_size,
        params.num_std_dev,
        params.initial_cash,
        params.trade_size,
    );
    BollingerStrategy::new(config)
}

// ==== Combined Stream with Order Book ====
/// Connects to combined trade+depth stream with order book reconstruction.
pub async fn connect_and_stream_with_orderbook(config: &EngineConfig) -> Result<()> {
    let url = config.websocket.combined_stream_url();
    info!("🔌 Connecting to combined stream: {}", url);

    let (ws_stream, response) = connect_async(&url).await?;

    info!("✅ WebSocket connected successfully");
    info!("   HTTP Status: {}", response.status());

    // == Initialize Order Book ==
    let mut orderbook = OrderBook::new(&config.websocket.symbol.to_uppercase());
    info!("📖 Order book initialized for: {}", orderbook.symbol());

    // == Initialize Strategies ==
    let mut strategies: Vec<BollingerStrategy> = config
        .strategies
        .iter()
        .filter(|s| s.enabled)
        .map(|params| create_strategy_from_params(params))
        .collect();

    info!("\n📈 Initialized {} strategies:", strategies.len());
    for params in config.strategies.iter().filter(|s| s.enabled) {
        info!("   - {} (window: {}, std_dev: {:.1}, trade_size: {})",
            params.name, params.window_size, params.num_std_dev, params.trade_size);
    }

    // == Initialize CSV Logger ==
    let mut csv_logger = if config.logging.csv_enabled {
        match CsvLogger::new(&config.logging.csv_path) {
            Ok(logger) => {
                info!("📝 CSV logger initialized: {}", config.logging.csv_path);
                Some(logger)
            }
            Err(e) => {
                warn!("⚠️  Failed to create CSV logger: {}", e);
                None
            }
        }
    } else {
        None
    };

    let (mut write, mut read) = ws_stream.split();

    let mut tick_count: u64 = 0;
    let mut trade_events: u64 = 0;
    let mut depth_events: u64 = 0;
    let mut last_trade_price: f64 = 0.0;
    let print_interval = config.logging.print_interval;

    info!("\n📡 Listening for combined stream events...\n");
    println!("{}", "=".repeat(140));

    while let Some(message) = read.next().await {
        match message {
            Ok(msg) => {
                match msg {
                    Message::Text(text) => {
                        tick_count += 1;

                        // == Parse Combined Stream Event ==
                        match serde_json::from_str::<CombinedStreamEvent>(&text) {
                            Ok(combined) => {
                                match combined.event_type() {
                                    StreamEventType::Trade => {
                                        // == Process Trade Event ==
                                        if let Ok(trade_event) = serde_json::from_value::<BinanceTradeEvent>(combined.data) {
                                            trade_events += 1;
                                            let trade: ParsedTrade = trade_event.into();
                                            last_trade_price = trade.price;

                                            // Process strategies
                                            for strategy in &mut strategies {
                                                if let Some(trade_record) = strategy.process_tick(trade.price, trade.timestamp_ms) {
                                                    log_strategy_trade(strategy, &trade_record, trade.price);

                                                    if let Some(ref mut logger) = csv_logger {
                                                        let total_pnl = strategy.portfolio().realized_pnl()
                                                            + strategy.portfolio().unrealized_pnl(trade.price);
                                                        let _ = logger.log_trade(
                                                            strategy.name(),
                                                            &trade_record,
                                                            strategy.portfolio().cash(),
                                                            strategy.portfolio().holdings(),
                                                            total_pnl,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    StreamEventType::Depth => {
                                        // == Process Depth Event ==
                                        if let Ok(depth_event) = serde_json::from_value::<BinanceDepthUpdate>(combined.data) {
                                            depth_events += 1;
                                            let bids = depth_event.parse_bids();
                                            let asks = depth_event.parse_asks();
                                            orderbook.apply_update(&bids, &asks, depth_event.final_update_id);
                                            debug!("📖 Order book updated: {} bids, {} asks",
                                                   orderbook.top_bids(5).len(), orderbook.top_asks(5).len());
                                        }
                                    }
                                    StreamEventType::Unknown(stream) => {
                                        debug!("Unknown stream type: {}", stream);
                                    }
                                }
                            }
                            Err(e) => {
                                warn!("⚠️  Failed to parse combined event: {}", e);
                            }
                        }

                        // == Periodic Summary ==
                        if tick_count % print_interval == 0 {
                            print_combined_summary(&strategies, &orderbook, last_trade_price, tick_count, trade_events, depth_events);
                        }
                    }
                    Message::Ping(data) => {
                        if let Err(e) = write.send(Message::Pong(data)).await {
                            error!("❌ Failed to send Pong: {}", e);
                        }
                    }
                    Message::Close(frame) => {
                        info!("🔴 WebSocket closed: {:?}", frame);
                        break;
                    }
                    _ => {}
                }
            }
            Err(e) => {
                error!("❌ WebSocket error: {}", e);
                return Err(TradingError::WebSocketError(e));
            }
        }
    }

    // == Final Summary ==
    println!("\n{}", "=".repeat(140));
    info!("📊 FINAL SESSION SUMMARY");
    println!("{}", "=".repeat(140));
    info!("Total ticks: {} | Trade events: {} | Depth events: {}", tick_count, trade_events, depth_events);
    info!("Last trade price: ${:.2}", last_trade_price);

    print_combined_summary(&strategies, &orderbook, last_trade_price, tick_count, trade_events, depth_events);

    if let Some(ref mut logger) = csv_logger {
        if let Err(e) = logger.flush() {
            warn!("⚠️  Failed to flush CSV: {}", e);
        } else {
            info!("📝 CSV log saved: {} records", logger.record_count());
        }
    }

    Ok(())
}

// ==== Combined Summary Display ====
fn print_combined_summary(
    strategies: &[BollingerStrategy],
    orderbook: &OrderBook,
    price: f64,
    tick: u64,
    trade_events: u64,
    depth_events: u64,
) {
    println!("\n{}", "-".repeat(140));
    println!(
        "📊 COMBINED SUMMARY @ Tick {} | Trade: ${:.2} | Mid: {}",
        tick,
        price,
        orderbook.mid_price().map_or("N/A".to_string(), |p| format!("${:.2}", p))
    );
    println!("{}", "-".repeat(140));

    // == Order Book Status ==
    if orderbook.is_valid() {
        println!("📖 {}", orderbook.summary());
        if let (Some(bid), Some(ask)) = (orderbook.best_bid(), orderbook.best_ask()) {
            println!("   Best Bid: ${:.2} ({:.4}) | Best Ask: ${:.2} ({:.4}) | Spread: ${:.2}",
                bid.price, bid.quantity, ask.price, ask.quantity,
                orderbook.spread().unwrap_or(0.0));
        }
    } else {
        println!("📖 Order Book: [BUILDING...]");
    }

    println!("{}", "-".repeat(140));

    // == Strategy Comparison ==
    println!(
        "{:<15} {:>10} {:>12} {:>10} {:>12} {:>12} {:>12} {:>8}",
        "Strategy", "Signal", "Cash", "Holdings", "Realized", "Unrealized", "Total Value", "Trades"
    );
    println!("{}", "-".repeat(140));

    let display_price = orderbook.mid_price().unwrap_or(price);

    for strategy in strategies {
        let state = strategy.state(display_price);
        let signal_str = match state.signal {
            Signal::Buy => "🟢 BUY",
            Signal::Sell => "🔴 SELL",
            Signal::Hold => "⚪ HOLD",
            Signal::NotReady => "⏳ WAIT",
        };

        println!(
            "{:<15} {:>10} ${:>10.2} {:>10.4} ${:>10.2} ${:>10.2} ${:>10.2} {:>8}",
            state.name,
            signal_str,
            state.cash,
            state.holdings,
            state.realized_pnl,
            state.unrealized_pnl,
            state.total_value,
            state.total_trades
        );
    }

    println!("{}", "-".repeat(140));
    println!("📈 Events: {} trades, {} depth updates", trade_events, depth_events);
    println!("{}", "-".repeat(140));
}

// ==== WebSocket Connection with Strategies (Legacy) ====
/// Connects to Binance and runs multiple strategies simultaneously.
/// Compares performance of different Bollinger configurations.
#[allow(dead_code)]
pub async fn connect_and_stream_with_strategies(url: &str) -> Result<()> {
    let config = EngineConfig::default();
    connect_and_stream_with_config(url, &config).await
}

// ==== Trade Message Processing ====
fn process_trade_message(json: &str) -> Result<ParsedTrade> {
    let event: BinanceTradeEvent = serde_json::from_str(json)?;
    Ok(ParsedTrade::from(event))
}

// ==== Strategy Trade Logging ====
fn log_strategy_trade(
    strategy: &BollingerStrategy,
    trade: &crate::portfolio::TradeRecord,
    _current_price: f64,
) {
    let side_icon = match trade.side {
        crate::portfolio::TradeSide::Buy => "🟢 BUY ",
        crate::portfolio::TradeSide::Sell => "🔴 SELL",
    };

    let pnl_str = if trade.realized_pnl != 0.0 {
        format!(" | P&L: ${:+.2}", trade.realized_pnl)
    } else {
        String::new()
    };

    println!(
        ">>> [{:>12}] {} @ ${:.2} | Cash: ${:.2} | Holdings: {:.4}{}",
        strategy.name(),
        side_icon,
        trade.price,
        strategy.portfolio().cash(),
        strategy.portfolio().holdings(),
        pnl_str
    );
}

// ==== Strategy Comparison ====
fn print_strategy_comparison(strategies: &[BollingerStrategy], price: f64, tick: u64) {
    println!("\n{}", "-".repeat(120));
    println!(
        "📊 STRATEGY COMPARISON @ Tick {} | Price: ${:.2}",
        tick, price
    );
    println!("{}", "-".repeat(120));
    println!(
        "{:<15} {:>10} {:>12} {:>10} {:>12} {:>12} {:>12} {:>8}",
        "Strategy", "Signal", "Cash", "Holdings", "Realized", "Unrealized", "Total Value", "Trades"
    );
    println!("{}", "-".repeat(120));

    for strategy in strategies {
        let state = strategy.state(price);
        let signal_str = match state.signal {
            Signal::Buy => "🟢 BUY",
            Signal::Sell => "🔴 SELL",
            Signal::Hold => "⚪ HOLD",
            Signal::NotReady => "⏳ WAIT",
        };

        println!(
            "{:<15} {:>10} ${:>10.2} {:>10.4} ${:>10.2} ${:>10.2} ${:>10.2} {:>8}",
            state.name,
            signal_str,
            state.cash,
            state.holdings,
            state.realized_pnl,
            state.unrealized_pnl,
            state.total_value,
            state.total_trades
        );
    }
    println!("{}", "-".repeat(120));
}

// ==== Unit Tests ====
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_trade_message() {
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

        let trade = process_trade_message(json).unwrap();

        assert!((trade.price - 43250.50).abs() < 0.01);
        assert_eq!(trade.timestamp_ms, 1672515782136);
    }

    #[test]
    fn test_invalid_json() {
        let result = process_trade_message("invalid json");
        assert!(result.is_err());
    }

    #[test]
    fn test_create_strategy_from_params() {
        let params = StrategyParams::moderate();
        let strategy = create_strategy_from_params(&params);

        assert_eq!(strategy.name(), "moderate");
    }
}
