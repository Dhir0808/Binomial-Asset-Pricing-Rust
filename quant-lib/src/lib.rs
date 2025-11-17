pub mod domain;
pub mod error;
pub mod pricing;
pub mod analytics;

// Re-export main types
pub use domain::{OptionParams, OptionType, OptionStyle, MarketParams};
pub use error::{Error, Result};
pub use pricing::binomial::{price_option, price_option_with_tree, BinomialParams, TreeNode};
pub use analytics::{calculate_delta, calculate_gamma, calculate_vega, calculate_theta, calculate_rho, convergence_analysis, ConvergencePoint};
