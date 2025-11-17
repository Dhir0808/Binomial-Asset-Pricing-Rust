use serde::{Deserialize, Serialize};
use crate::error::{Error, Result};

/// Market parameters for option pricing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketParams {
    /// Risk-free interest rate (annualized)
    pub rate: f64,
    /// Volatility (annualized)
    pub volatility: f64,
    /// Dividend yield (annualized, optional)
    pub dividend_yield: f64,
    /// Number of steps in the binomial tree
    pub steps: usize,
}

impl MarketParams {
    /// Create new market parameters
    pub fn new(rate: f64, volatility: f64, dividend_yield: f64, steps: usize) -> Self {
        Self {
            rate,
            volatility,
            dividend_yield,
            steps,
        }
    }

    /// Create market parameters without dividend yield
    pub fn without_dividends(rate: f64, volatility: f64, steps: usize) -> Self {
        Self::new(rate, volatility, 0.0, steps)
    }

    /// Validate market parameters
    pub fn validate(&self) -> Result<()> {
        if self.volatility < 0.0 {
            return Err(Error::InvalidVolatility(self.volatility));
        }
        if self.steps < 1 {
            return Err(Error::InvalidSteps(self.steps));
        }
        // Rate and dividend can technically be negative (negative rates exist)
        // but we'll warn if they seem unreasonable
        if self.rate < -1.0 || self.rate > 1.0 {
            return Err(Error::InvalidRate(self.rate));
        }
        if self.dividend_yield < -0.5 || self.dividend_yield > 0.5 {
            return Err(Error::InvalidDividend(self.dividend_yield));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_market_params() {
        let params = MarketParams::new(0.05, 0.2, 0.02, 100);
        assert!(params.validate().is_ok());
    }

    #[test]
    fn test_invalid_volatility() {
        let params = MarketParams::new(0.05, -0.2, 0.0, 100);
        assert!(params.validate().is_err());
    }

    #[test]
    fn test_invalid_steps() {
        let params = MarketParams::new(0.05, 0.2, 0.0, 0);
        assert!(params.validate().is_err());
    }

    #[test]
    fn test_without_dividends() {
        let params = MarketParams::without_dividends(0.05, 0.2, 100);
        assert_eq!(params.dividend_yield, 0.0);
        assert!(params.validate().is_ok());
    }
}

