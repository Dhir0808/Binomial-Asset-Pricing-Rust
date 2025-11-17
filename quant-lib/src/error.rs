use thiserror::Error;

/// Custom error type for the quant library
#[derive(Error, Debug, Clone)]
pub enum Error {
    #[error("Invalid spot price: {0}. Must be positive.")]
    InvalidSpot(f64),
    
    #[error("Invalid strike price: {0}. Must be positive.")]
    InvalidStrike(f64),
    
    #[error("Invalid maturity: {0}. Must be positive.")]
    InvalidMaturity(f64),
    
    #[error("Invalid volatility: {0}. Must be non-negative.")]
    InvalidVolatility(f64),
    
    #[error("Invalid risk-free rate: {0}")]
    InvalidRate(f64),
    
    #[error("Invalid dividend yield: {0}")]
    InvalidDividend(f64),
    
    #[error("Invalid number of steps: {0}. Must be at least 1.")]
    InvalidSteps(usize),
    
    #[error("Invalid binomial parameters: {0}")]
    InvalidBinomialParams(String),
    
    #[error("Calculation error: {0}")]
    CalculationError(String),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

/// Convenience Result type
pub type Result<T> = std::result::Result<T, Error>;

