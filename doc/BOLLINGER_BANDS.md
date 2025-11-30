# Bollinger Bands Strategy

## What are Bollinger Bands?

Bollinger Bands are a technical analysis tool developed by John Bollinger in the 1980s. They consist of three lines:

1. **Middle Band** - Simple Moving Average (SMA)
2. **Upper Band** - SMA + (K × Standard Deviation)
3. **Lower Band** - SMA - (K × Standard Deviation)

## Mathematical Formulas

### Simple Moving Average (SMA)
```
SMA = (P₁ + P₂ + ... + Pₙ) / N

Where:
  P = Price at each period
  N = Number of periods (default: 20)
```

### Standard Deviation (σ)
```
σ = √[ Σ(Pᵢ - SMA)² / N ]

Where:
  Pᵢ = Price at period i
  SMA = Simple Moving Average
  N = Number of periods
```

### Bollinger Bands
```
Middle Band = SMA(N)
Upper Band  = SMA(N) + K × σ
Lower Band  = SMA(N) - K × σ

Where:
  N = 20 (default period)
  K = 2.0 (default multiplier)
```

## Trading Strategy

### Buy Signal
```
IF price < Lower Band
AND cash >= price
THEN BUY 1 unit
```

**Rationale**: Price below lower band suggests oversold condition, potential bounce.

### Sell Signal
```
IF price > Upper Band
AND holdings > 0
THEN SELL 1 unit
```

**Rationale**: Price above upper band suggests overbought condition, potential pullback.

### Hold
```
IF Lower Band ≤ price ≤ Upper Band
THEN HOLD (no action)
```

## Visual Representation

```
Price
  │
  │    ╭─────────────────────────╮  ← Upper Band (SMA + 2σ)
  │   ╱                           ╲
  │  ╱   ●  ●                      ╲  ← SELL signals
  │ ╱  ●      ●  ●                  ╲
  │╱ ●          ●  ●  ●              ╲
  │─────────────────────────────────── ← Middle Band (SMA)
  │╲              ●  ●  ●           ╱
  │ ╲               ●      ●       ╱
  │  ╲                ●  ●        ╱  ← BUY signals
  │   ╲                          ╱
  │    ╰─────────────────────────╯  ← Lower Band (SMA - 2σ)
  │
  └────────────────────────────────────▶ Time
```

## Parameters

| Parameter | Default | Description |
|-----------|---------|-------------|
| `window_size` | 20 | Number of periods for SMA |
| `num_std_dev` | 2.0 | Standard deviation multiplier |

## Example Calculation

Given prices: `[100, 102, 101, 103, 105, 104, 106, 108, 107, 109]`

```
N = 10
SMA = (100+102+101+103+105+104+106+108+107+109) / 10 = 104.5

Variance = [(100-104.5)² + (102-104.5)² + ... + (109-104.5)²] / 10
         = [20.25 + 6.25 + 12.25 + 2.25 + 0.25 + 0.25 + 2.25 + 12.25 + 6.25 + 20.25] / 10
         = 82.5 / 10 = 8.25

σ = √8.25 ≈ 2.87

Upper Band = 104.5 + (2 × 2.87) = 110.24
Lower Band = 104.5 - (2 × 2.87) = 98.76
```

## Limitations

1. **Lagging Indicator** - Based on historical data
2. **False Signals** - Can trigger in strong trends
3. **Parameter Sensitivity** - Results vary with N and K
4. **No Volume Consideration** - Ignores trading volume

## Implementation Notes

- Use `VecDeque` for efficient rolling window
- Compute incrementally when possible
- Handle edge case: window not full yet
