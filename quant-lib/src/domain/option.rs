use serde::{Deserialize, Serialize};
use crate::error::{Error, Result};

/// Type of option (Call or Put)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionType {
    Call,
    Put,
}

/// Style of option exercise
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionStyle {
    European,
    // American can be added later
}

/// Option parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionParams {
    /// Current spot price of the underlying asset
    pub spot: f64,
    /// Strike price
    pub strike: f64,
    /// Time to maturity in years
    pub maturity: f64,
    /// Type of option (Call or Put)
    pub option_type: OptionType,
    /// Style of option (European, American)
    pub style: OptionStyle,
}

impl OptionParams {
    /// Create new option parameters
    pub fn new(
        spot: f64,
        strike: f64,
        maturity: f64,
        option_type: OptionType,
        style: OptionStyle,
    ) -> Self {
        Self {
            spot,
            strike,
            maturity,
            option_type,
            style,
        }
    }

    /// Validate option parameters
    pub fn validate(&self) -> Result<()> {
        if self.spot <= 0.0 {
            return Err(Error::InvalidSpot(self.spot));
        }
        if self.strike <= 0.0 {
            return Err(Error::InvalidStrike(self.strike));
        }
        if self.maturity <= 0.0 {
            return Err(Error::InvalidMaturity(self.maturity));
        }
        Ok(())
    }

    /// Calculate the payoff at expiration for a given stock price
    pub fn payoff(&self, stock_price: f64) -> f64 {
        match self.option_type {
            OptionType::Call => (stock_price - self.strike).max(0.0),
            OptionType::Put => (self.strike - stock_price).max(0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_option_params() {
        let params = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        assert!(params.validate().is_ok());
    }

    #[test]
    fn test_invalid_spot() {
        let params = OptionParams::new(-100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        assert!(params.validate().is_err());
    }

    #[test]
    fn test_invalid_strike() {
        let params = OptionParams::new(100.0, 0.0, 1.0, OptionType::Call, OptionStyle::European);
        assert!(params.validate().is_err());
    }

    #[test]
    fn test_invalid_maturity() {
        let params = OptionParams::new(100.0, 100.0, -1.0, OptionType::Call, OptionStyle::European);
        assert!(params.validate().is_err());
    }

    #[test]
    fn test_call_payoff() {
        let params = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        assert_eq!(params.payoff(110.0), 10.0);
        assert_eq!(params.payoff(90.0), 0.0);
        assert_eq!(params.payoff(100.0), 0.0);
    }

    #[test]
    fn test_put_payoff() {
        let params = OptionParams::new(100.0, 100.0, 1.0, OptionType::Put, OptionStyle::European);
        assert_eq!(params.payoff(110.0), 0.0);
        assert_eq!(params.payoff(90.0), 10.0);
        assert_eq!(params.payoff(100.0), 0.0);
    }
}

