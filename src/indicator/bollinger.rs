//! Bollinger Bands Indicator
//!
//! Implements the Bollinger Bands technical indicator with configurable parameters.
//! Supports multiple instances with different configurations for strategy comparison.

use std::collections::VecDeque;

// ==== Bollinger Bands Configuration ====
/// Configuration for a Bollinger Bands indicator instance.
/// Different configurations allow comparing multiple strategies.
#[derive(Debug, Clone)]
pub struct BollingerConfig {
    /// Name/identifier for this strategy instance
    pub name: String,
    /// Window size for SMA calculation (default: 20)
    pub window_size: usize,
    /// Number of standard deviations for bands (default: 2.0)
    pub num_std_dev: f64,
}

impl Default for BollingerConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            window_size: 20,
            num_std_dev: 2.0,
        }
    }
}

impl BollingerConfig {
    // ==== Constructor ====
    /// Creates a new Bollinger configuration with custom parameters.
    pub fn new(name: &str, window_size: usize, num_std_dev: f64) -> Self {
        Self {
            name: name.to_string(),
            window_size,
            num_std_dev,
        }
    }
}

// ==== Bollinger Bands Result ====
/// The computed Bollinger Bands values at a point in time.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct BollingerBands {
    /// Simple Moving Average (middle band)
    pub sma: f64,
    /// Upper band (SMA + K * std_dev)
    pub upper: f64,
    /// Lower band (SMA - K * std_dev)
    pub lower: f64,
    /// Standard deviation
    pub std_dev: f64,
}

// ==== Bollinger Indicator ====
/// Rolling window Bollinger Bands calculator.
/// Maintains a fixed-size window of prices and computes bands on each update.
#[derive(Debug)]
pub struct BollingerIndicator {
    /// Configuration for this indicator
    config: BollingerConfig,
    /// Rolling window of prices
    prices: VecDeque<f64>,
}

#[allow(dead_code)]
impl BollingerIndicator {
    // ==== Constructor ====
    /// Creates a new Bollinger indicator with the given configuration.
    pub fn new(config: BollingerConfig) -> Self {
        Self {
            prices: VecDeque::with_capacity(config.window_size),
            config,
        }
    }

    // ==== Default Constructor ====
    /// Creates a new Bollinger indicator with default parameters (N=20, K=2.0).
    pub fn with_defaults() -> Self {
        Self::new(BollingerConfig::default())
    }

    // ==== Get Config ====
    /// Returns a reference to the configuration.
    pub fn config(&self) -> &BollingerConfig {
        &self.config
    }

    // ==== Get Name ====
    /// Returns the strategy name.
    pub fn name(&self) -> &str {
        &self.config.name
    }

    // ==== Update Price ====
    /// Adds a new price to the rolling window.
    /// Removes oldest price if window is full.
    pub fn update(&mut self, price: f64) {
        if self.prices.len() >= self.config.window_size {
            self.prices.pop_front();
        }
        self.prices.push_back(price);
    }

    // ==== Check if Ready ====
    /// Returns true if the window has enough data to compute bands.
    pub fn is_ready(&self) -> bool {
        self.prices.len() >= self.config.window_size
    }

    // ==== Current Window Size ====
    /// Returns the current number of prices in the window.
    pub fn current_size(&self) -> usize {
        self.prices.len()
    }

    // ==== Compute Bands ====
    /// Computes the Bollinger Bands from the current window.
    /// Returns None if window is not full yet.
    pub fn compute(&self) -> Option<BollingerBands> {
        if !self.is_ready() {
            return None;
        }

        let sma = self.calculate_sma();
        let std_dev = self.calculate_std_dev(sma);
        let band_width = self.config.num_std_dev * std_dev;

        Some(BollingerBands {
            sma,
            upper: sma + band_width,
            lower: sma - band_width,
            std_dev,
        })
    }

    // ==== Calculate SMA ====
    /// Calculates the Simple Moving Average of prices in the window.
    fn calculate_sma(&self) -> f64 {
        let sum: f64 = self.prices.iter().sum();
        sum / self.prices.len() as f64
    }

    // ==== Calculate Standard Deviation ====
    /// Calculates the population standard deviation.
    fn calculate_std_dev(&self, mean: f64) -> f64 {
        let variance: f64 = self.prices
            .iter()
            .map(|&price| {
                let diff = price - mean;
                diff * diff
            })
            .sum::<f64>() / self.prices.len() as f64;

        variance.sqrt()
    }
}

// ==== Unit Tests ====
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bollinger_config_default() {
        let config = BollingerConfig::default();
        assert_eq!(config.window_size, 20);
        assert!((config.num_std_dev - 2.0).abs() < 0.001);
    }

    #[test]
    fn test_bollinger_config_custom() {
        let config = BollingerConfig::new("aggressive", 10, 1.5);
        assert_eq!(config.name, "aggressive");
        assert_eq!(config.window_size, 10);
        assert!((config.num_std_dev - 1.5).abs() < 0.001);
    }

    #[test]
    fn test_bollinger_not_ready() {
        let mut indicator = BollingerIndicator::with_defaults();
        
        // Add only 5 prices (need 20)
        for i in 0..5 {
            indicator.update(100.0 + i as f64);
        }
        
        assert!(!indicator.is_ready());
        assert!(indicator.compute().is_none());
    }

    #[test]
    fn test_bollinger_ready_after_window_filled() {
        let config = BollingerConfig::new("test", 5, 2.0);
        let mut indicator = BollingerIndicator::new(config);
        
        // Add exactly 5 prices
        for i in 0..5 {
            indicator.update(100.0 + i as f64);
        }
        
        assert!(indicator.is_ready());
        assert!(indicator.compute().is_some());
    }

    #[test]
    fn test_bollinger_sma_calculation() {
        let config = BollingerConfig::new("test", 5, 2.0);
        let mut indicator = BollingerIndicator::new(config);
        
        // Prices: 100, 102, 104, 106, 108 -> SMA = 104
        indicator.update(100.0);
        indicator.update(102.0);
        indicator.update(104.0);
        indicator.update(106.0);
        indicator.update(108.0);
        
        let bands = indicator.compute().unwrap();
        assert!((bands.sma - 104.0).abs() < 0.001);
    }

    #[test]
    fn test_bollinger_bands_symmetry() {
        let config = BollingerConfig::new("test", 5, 2.0);
        let mut indicator = BollingerIndicator::new(config);
        
        for i in 0..5 {
            indicator.update(100.0 + i as f64);
        }
        
        let bands = indicator.compute().unwrap();
        
        // Upper and lower should be equidistant from SMA
        let upper_dist = bands.upper - bands.sma;
        let lower_dist = bands.sma - bands.lower;
        assert!((upper_dist - lower_dist).abs() < 0.001);
    }

    #[test]
    fn test_bollinger_rolling_window() {
        let config = BollingerConfig::new("test", 3, 2.0);
        let mut indicator = BollingerIndicator::new(config);
        
        // Fill window: [100, 101, 102]
        indicator.update(100.0);
        indicator.update(101.0);
        indicator.update(102.0);
        
        let bands1 = indicator.compute().unwrap();
        assert!((bands1.sma - 101.0).abs() < 0.001);
        
        // Add new price, window becomes: [101, 102, 200]
        indicator.update(200.0);
        
        let bands2 = indicator.compute().unwrap();
        let expected_sma = (101.0 + 102.0 + 200.0) / 3.0;
        assert!((bands2.sma - expected_sma).abs() < 0.001);
    }

    #[test]
    fn test_bollinger_std_dev_zero_variance() {
        let config = BollingerConfig::new("test", 3, 2.0);
        let mut indicator = BollingerIndicator::new(config);
        
        // All same prices -> std_dev = 0
        indicator.update(100.0);
        indicator.update(100.0);
        indicator.update(100.0);
        
        let bands = indicator.compute().unwrap();
        assert!((bands.std_dev - 0.0).abs() < 0.001);
        assert!((bands.upper - bands.sma).abs() < 0.001);
        assert!((bands.lower - bands.sma).abs() < 0.001);
    }
}
