# High-Frequency Async Trading Engine

A learning project exploring high-frequency trading concepts in Rust. This engine connects to real-time cryptocurrency market data via WebSocket, reconstructs a local order book, and executes a Bollinger Bands mean-reversion strategy with virtual portfolio simulation.

---

## Table of Contents

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [How It Works](#how-it-works)
4. [Project Structure](#project-structure)
5. [Getting Started](#getting-started)
6. [Configuration](#configuration)
7. [Testing](#testing)
8. [Technical Details](#technical-details)

---

## Overview

This project was built as a hands-on exploration of:

- Asynchronous Rust programming with Tokio
- Real-time WebSocket data streaming
- Order book reconstruction from market depth data
- Technical indicator computation (Bollinger Bands)
- Trading strategy implementation and backtesting
- Portfolio management and P&L tracking

The engine connects to Binance public WebSocket feeds, processes trade and depth events in real-time, and runs multiple trading strategies simultaneously for performance comparison.

---

## Architecture

```
                                 TRADING ENGINE ARCHITECTURE
    
    +------------------+
    |   Binance WS     |
    |  Combined Stream |
    |  (trade + depth) |
    +--------+---------+
             |
             v
    +--------+---------+
    |  WebSocket       |
    |  Handler         |
    |  (Tokio Async)   |
    +--------+---------+
             |
             +------------------+------------------+
             |                                     |
             v                                     v
    +--------+---------+                  +--------+---------+
    |  Trade Parser    |                  |  Depth Parser    |
    |  BinanceTradeEvent                  |  BinanceDepthUpdate
    +--------+---------+                  +--------+---------+
             |                                     |
             v                                     v
    +--------+---------+                  +--------+---------+
    |  Price Window    |                  |  Order Book      |
    |  (Rolling N)     |                  |  (BTreeMap)      |
    +--------+---------+                  |  - Bids          |
             |                            |  - Asks          |
             |                            |  - Mid-price     |
             |                            |  - Spread        |
             |                            |  - Imbalance     |
             |                            +--------+---------+
             |                                     |
             +------------------+------------------+
                                |
                                v
                   +------------+------------+
                   |                         |
                   v                         v
    +--------------+-------+  +--------------+-------+  +------------------+
    |  Conservative        |  |  Moderate            |  |  Aggressive      |
    |  Strategy            |  |  Strategy            |  |  Strategy        |
    |  (N=30, K=2.5)       |  |  (N=20, K=2.0)       |  |  (N=10, K=1.5)   |
    +--------------+-------+  +--------------+-------+  +--------+---------+
                   |                         |                   |
                   v                         v                   v
    +--------------+-------+  +--------------+-------+  +--------+---------+
    |  Portfolio           |  |  Portfolio           |  |  Portfolio       |
    |  - Cash              |  |  - Cash              |  |  - Cash          |
    |  - Holdings          |  |  - Holdings          |  |  - Holdings      |
    |  - Realized P&L      |  |  - Realized P&L      |  |  - Realized P&L  |
    |  - Unrealized P&L    |  |  - Unrealized P&L    |  |  - Unrealized P&L|
    +----------------------+  +----------------------+  +------------------+
                   |                         |                   |
                   +------------+------------+-------------------+
                                |
                                v
                   +------------+------------+
                   |  CSV Logger             |
                   |  (Optional)             |
                   +-------------------------+
```

---

## How It Works

### 1. Data Ingestion

The engine connects to Binance WebSocket combined stream, receiving two types of events:

- Trade events: Individual executed trades with price and quantity
- Depth events: Order book updates with bid/ask level changes

### 2. Order Book Reconstruction

Depth events are processed to maintain a local order book using BTreeMap for efficient price-level operations:

```
Order Book State
----------------
Best Bid: $97,250.00 (1.5 BTC)    Best Ask: $97,250.50 (0.8 BTC)
         $97,249.50 (2.0 BTC)              $97,251.00 (1.2 BTC)
         $97,249.00 (0.5 BTC)              $97,251.50 (0.3 BTC)

Mid-Price: $97,250.25
Spread: $0.50
Imbalance: +12.5% (buying pressure)
```

### 3. Bollinger Bands Computation

For each incoming trade, the engine updates a rolling price window and computes Bollinger Bands:

```
Bollinger Bands Formula
-----------------------
Middle Band = SMA(price, N)
Upper Band  = SMA + (K x Standard Deviation)
Lower Band  = SMA - (K x Standard Deviation)

Where:
  N = Window size (number of periods)
  K = Standard deviation multiplier
```

### 4. Signal Generation

The strategy generates trading signals based on price position relative to the bands:

```
Signal Logic
------------
BUY:  price < Lower Band  AND  sufficient cash available
SELL: price > Upper Band  AND  holdings > 0
HOLD: otherwise
```

### 5. Portfolio Management

Each strategy maintains an independent virtual portfolio tracking:

- Cash balance
- Asset holdings
- Average buy price
- Realized P&L (from closed positions)
- Unrealized P&L (from open positions)

---

## Project Structure

```
src/
+-- main.rs                 Entry point, configuration loading, startup
+-- config.rs               TOML configuration management
+-- error.rs                Unified error types (thiserror)
|
+-- models/
|   +-- mod.rs              Module exports
|   +-- trade_event.rs      Binance trade event parsing
|   +-- depth_event.rs      Binance depth event parsing
|
+-- orderbook/
|   +-- mod.rs              Order book reconstruction (BTreeMap-based)
|
+-- indicator/
|   +-- mod.rs              Module exports
|   +-- bollinger.rs        Bollinger Bands indicator
|
+-- strategy/
|   +-- mod.rs              Module exports
|   +-- bollinger_strategy.rs   Trading strategy implementation
|
+-- portfolio/
|   +-- mod.rs              Portfolio and P&L tracking
|
+-- websocket/
|   +-- mod.rs              WebSocket connection and event handling
|
+-- logger/
    +-- mod.rs              CSV trade logging
```

---

## Getting Started

### Prerequisites

- Rust 1.70 or later
- Internet connection (for Binance WebSocket)

### Build

```bash
cd high_freq_async_trading_eng_boll_bands
cargo build --release
```

### Run

```bash
# Run with default configuration
cargo run --release

# The engine will:
# 1. Create config.toml if it does not exist
# 2. Connect to Binance WebSocket
# 3. Start processing market data
# 4. Display strategy comparison every 100 ticks
```

### Sample Output

```
+------------------------------------------------------------------+
|     HIGH-FREQUENCY ASYNC TRADING ENGINE                          |
|     Bollinger Bands Multi-Strategy Comparison                    |
+------------------------------------------------------------------+

----------------------------------------------------------------------------
COMBINED SUMMARY @ Tick 100 | Trade: $97250.50 | Mid: $97250.25
----------------------------------------------------------------------------
[BTCUSDT] Mid: $97250.25 | Spread: $0.50 | Imbalance: 12.50%
   Best Bid: $97250.00 (1.5000) | Best Ask: $97250.50 (0.8000)
----------------------------------------------------------------------------
Strategy          Signal         Cash   Holdings    Realized  Unrealized Total Value   Trades
----------------------------------------------------------------------------
conservative        HOLD   $99783.75     0.5000       $0.00      $24.75   $99808.50        1
moderate            HOLD   $99752.00     1.0000       $0.00      $52.00   $99804.00        1
aggressive          SELL   $99510.00     2.0000       $0.00     $110.00   $99620.00        1
----------------------------------------------------------------------------
Events: 85 trades, 15 depth updates
----------------------------------------------------------------------------
```

---

## Configuration

Edit `config.toml` to customize the engine behavior:

```toml
[websocket]
url = "wss://stream.binance.com:9443"
symbol = "btcusdt"
enable_orderbook = true
depth_frequency = "100ms"
auto_reconnect = true
max_reconnect_attempts = 5

[logging]
csv_enabled = true
csv_path = "trades.csv"
print_interval = 100
log_level = "info"

[[strategies]]
name = "conservative"
initial_cash = 100000.0
trade_size = 0.5
window_size = 30
num_std_dev = 2.5
enabled = true

[[strategies]]
name = "moderate"
initial_cash = 100000.0
trade_size = 1.0
window_size = 20
num_std_dev = 2.0
enabled = true

[[strategies]]
name = "aggressive"
initial_cash = 100000.0
trade_size = 2.0
window_size = 10
num_std_dev = 1.5
enabled = true
```

### Strategy Parameters

| Parameter     | Description                          | Conservative | Moderate | Aggressive |
|---------------|--------------------------------------|--------------|----------|------------|
| window_size   | SMA period (N)                       | 30           | 20       | 10         |
| num_std_dev   | Band width multiplier (K)            | 2.5          | 2.0      | 1.5        |
| trade_size    | Units per trade                      | 0.5          | 1.0      | 2.0        |
| initial_cash  | Starting portfolio balance           | $100,000     | $100,000 | $100,000   |

---

## Testing

The project includes 49 unit tests covering all modules:

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific module tests
cargo test orderbook
cargo test bollinger
cargo test portfolio
cargo test strategy
```

### Test Coverage

- Order book operations (updates, best bid/ask, spread, imbalance)
- Bollinger Bands computation (SMA, standard deviation, band symmetry)
- Portfolio operations (buy, sell, P&L calculation)
- Strategy signal generation (buy, sell, hold conditions)
- Event parsing (trade events, depth events)

---

## Technical Details

### Dependencies

| Crate              | Purpose                              |
|--------------------|--------------------------------------|
| tokio              | Async runtime                        |
| tokio-tungstenite  | WebSocket client                     |
| futures-util       | Stream utilities                     |
| serde / serde_json | JSON serialization                   |
| tracing            | Structured logging                   |
| thiserror / anyhow | Error handling                       |
| chrono             | Timestamp handling                   |
| csv                | Trade logging                        |
| toml               | Configuration parsing                |

### Performance Characteristics

| Operation              | Complexity |
|------------------------|------------|
| Order book update      | O(log n)   |
| Best bid/ask lookup    | O(1)       |
| Bollinger computation  | O(n)       |
| Trade execution        | O(1)       |

### Memory Usage

- Approximately 10MB baseline
- Rolling window: N prices per strategy
- Order book: Variable based on market depth

---

## Author

Charles Leroy

---

## Disclaimer

This project is for educational purposes only. It is not intended for actual trading. The strategies implemented are simplified demonstrations and should not be used with real funds.
