# Binance WebSocket API Reference

## Trade Stream

### Endpoint
```
wss://stream.binance.com:9443/ws/<symbol>@trade
```

### Example
```
wss://stream.binance.com:9443/ws/btcusdt@trade
```

### Message Format

```json
{
  "e": "trade",        // Event type
  "E": 1672515782136,  // Event time (ms)
  "s": "BTCUSDT",      // Symbol
  "t": 12345,          // Trade ID
  "p": "43250.00",     // Price
  "q": "0.001",        // Quantity
  "b": 88,             // Buyer order ID
  "a": 50,             // Seller order ID
  "T": 1672515782136,  // Trade time (ms)
  "m": true,           // Is buyer the market maker?
  "M": true            // Ignore
}
```

### Field Descriptions

| Field | Type | Description |
|-------|------|-------------|
| `e` | string | Event type (always "trade") |
| `E` | u64 | Event timestamp in milliseconds |
| `s` | string | Trading symbol (e.g., "BTCUSDT") |
| `t` | u64 | Unique trade ID |
| `p` | string | Trade price (string for precision) |
| `q` | string | Trade quantity (string for precision) |
| `b` | u64 | Buyer order ID |
| `a` | u64 | Seller order ID |
| `T` | u64 | Trade timestamp in milliseconds |
| `m` | bool | Is the buyer the market maker? |
| `M` | bool | Ignore (legacy field) |

### Understanding `m` (is_buyer_maker)

- `m = true` → Buyer is the maker → Trade was a **SELL** (taker sold)
- `m = false` → Buyer is the taker → Trade was a **BUY** (taker bought)

## Available Symbols

Common trading pairs:
- `btcusdt` - Bitcoin/USDT
- `ethusdt` - Ethereum/USDT
- `bnbusdt` - BNB/USDT
- `solusdt` - Solana/USDT

## Rate Limits

- WebSocket connections: 5 per IP per second
- Messages: No explicit limit (stream-based)
- Recommended: Handle reconnection gracefully

## Connection Management

### Ping/Pong
- Server sends `Ping` frames periodically
- Client must respond with `Pong` to keep connection alive
- Connection timeout: ~24 hours without activity

### Reconnection Strategy
```rust
loop {
    match connect().await {
        Ok(_) => break,
        Err(e) => {
            sleep(Duration::from_secs(5)).await;
            continue;
        }
    }
}
```

## Alternative Endpoints

| Region | Endpoint |
|--------|----------|
| Global | `wss://stream.binance.com:9443` |
| US | `wss://stream.binance.us:9443` |
| Testnet | `wss://testnet.binance.vision` |

## References

- [Binance API Documentation](https://binance-docs.github.io/apidocs/spot/en/)
- [WebSocket Streams](https://binance-docs.github.io/apidocs/spot/en/#websocket-market-streams)
