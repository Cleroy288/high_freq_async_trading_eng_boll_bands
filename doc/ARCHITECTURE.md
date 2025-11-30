# Architecture Documentation

## Overview

High-Frequency Async Trading Engine implementing Bollinger Bands strategy in Rust.
This document provides technical details about the system architecture and design decisions.

---

## System Architecture

```
                              DATA FLOW DIAGRAM
    
    +------------------+
    |   Binance WS     |
    |  Combined Stream |
    +--------+---------+
             |
             | JSON Messages
             v
    +--------+---------+
    |  WebSocket       |
    |  Handler         |
    |  (Tokio Async)   |
    +--------+---------+
             |
             | Parsed Events
             +------------------+------------------+
             |                                     |
             v                                     v
    +--------+---------+                  +--------+---------+
    |  Trade Events    |                  |  Depth Events    |
    |  - Price         |                  |  - Bid updates   |
    |  - Quantity      |                  |  - Ask updates   |
    |  - Timestamp     |                  |  - Update ID     |
    +--------+---------+                  +--------+---------+
             |                                     |
             v                                     v
    +--------+---------+                  +--------+---------+
    |  Price Window    |                  |  Order Book      |
    |  VecDeque<f64>   |                  |  BTreeMap<i64,   |
    |  (Rolling N)     |                  |          f64>    |
    +--------+---------+                  +------------------+
             |
             v
    +--------+---------+
    |  Bollinger       |
    |  Indicator       |
    |  - SMA           |
    |  - Std Dev       |
    |  - Upper/Lower   |
    +--------+---------+
             |
             v
    +--------+---------+
    |  Strategy        |
    |  - Signal Gen    |
    |  - Trade Exec    |
    +--------+---------+
             |
             v
    +--------+---------+
    |  Portfolio       |
    |  - Cash          |
    |  - Holdings      |
    |  - P&L           |
    +--------+---------+
             |
             v
    +--------+---------+
    |  Logger          |
    |  - Console       |
    |  - CSV           |
    +------------------+
```

---

## Module Structure

```
src/
+-- main.rs                 Application entry point
+-- config.rs               Configuration management
+-- error.rs                Error types
|
+-- models/
|   +-- trade_event.rs      Trade event parsing
|   +-- depth_event.rs      Depth event parsing
|
+-- orderbook/
|   +-- mod.rs              Order book reconstruction
|
+-- indicator/
|   +-- bollinger.rs        Bollinger Bands computation
|
+-- strategy/
|   +-- bollinger_strategy.rs   Strategy implementation
|
+-- portfolio/
|   +-- mod.rs              Portfolio management
|
+-- websocket/
|   +-- mod.rs              WebSocket handling
|
+-- logger/
    +-- mod.rs              CSV logging
```

---

## Component Details

### WebSocket Handler

Manages connection to Binance combined stream:
- Trade stream: `{symbol}@trade`
- Depth stream: `{symbol}@depth@{frequency}`

Handles:
- Connection establishment
- Message parsing and routing
- Ping/Pong keepalive
- Reconnection logic

### Order Book

BTreeMap-based order book with:
- Integer keys for precise price comparisons
- Separate bid/ask sides
- O(log n) updates
- O(1) best bid/ask retrieval

Key methods:
- `apply_update()`: Batch update from depth events
- `mid_price()`: (best_bid + best_ask) / 2
- `spread()`: best_ask - best_bid
- `imbalance()`: (bid_vol - ask_vol) / total_vol

### Bollinger Indicator

Rolling window implementation:
- VecDeque for efficient front removal
- Configurable window size (N)
- Configurable standard deviation multiplier (K)

Computation:
```
SMA = sum(prices) / N
StdDev = sqrt(sum((price - SMA)^2) / N)
Upper = SMA + K * StdDev
Lower = SMA - K * StdDev
```

### Strategy

Signal generation logic:
```
if price < lower_band AND can_buy:
    return BUY
if price > upper_band AND can_sell:
    return SELL
return HOLD
```

### Portfolio

Tracks:
- Cash balance
- Holdings quantity
- Average buy price
- Realized P&L (closed positions)
- Unrealized P&L (open positions)
- Trade history

---

## Configuration

TOML-based configuration with:
- WebSocket settings
- Multiple strategy definitions
- Logging options

Default strategies:
| Name         | Window | Std Dev | Trade Size |
|--------------|--------|---------|------------|
| Conservative | 30     | 2.5     | 0.5        |
| Moderate     | 20     | 2.0     | 1.0        |
| Aggressive   | 10     | 1.5     | 2.0        |

---

## Design Decisions

### Async Architecture

- Tokio runtime for non-blocking I/O
- Single-threaded event loop (sufficient for this use case)
- futures-util for stream processing

### Error Handling

- thiserror for typed errors
- anyhow for application-level errors
- No panics in production code paths

### Data Precision

- Prices stored as String from Binance (preserves precision)
- Converted to f64 for calculations
- Order book uses integer keys (price * precision)

### Memory Efficiency

- Fixed-size rolling window (VecDeque)
- BTreeMap for order book (automatic cleanup on zero quantity)
- Streaming processing (no buffering)

---

## Performance

| Operation              | Complexity |
|------------------------|------------|
| Order book update      | O(log n)   |
| Best bid/ask           | O(1)       |
| Bollinger computation  | O(n)       |
| Trade execution        | O(1)       |

Memory footprint: ~10MB baseline

---

## Testing

49 unit tests covering:
- Order book operations
- Bollinger Bands computation
- Portfolio operations
- Strategy signal generation
- Event parsing

Run tests:
```bash
cargo test
```
