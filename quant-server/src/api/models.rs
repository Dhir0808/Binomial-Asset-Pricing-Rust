use serde::{Deserialize, Serialize};
use quant_lib::{OptionType, OptionStyle, BinomialParams, TreeNode, ConvergencePoint};

/// Request for pricing an option
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingRequest {
    pub spot: f64,
    pub strike: f64,
    pub maturity: f64,
    pub option_type: OptionType,
    pub style: OptionStyle,
    pub rate: f64,
    pub volatility: f64,
    pub dividend_yield: f64,
    pub steps: usize,
}

/// Response for pricing request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingResponse {
    pub price: f64,
    pub delta: Option<f64>,
    pub gamma: Option<f64>,
    pub vega: Option<f64>,
    pub theta: Option<f64>,
    pub rho: Option<f64>,
}

/// Request for tree visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeRequest {
    pub spot: f64,
    pub strike: f64,
    pub maturity: f64,
    pub option_type: OptionType,
    pub style: OptionStyle,
    pub rate: f64,
    pub volatility: f64,
    pub dividend_yield: f64,
    pub steps: usize,
}

/// Response for tree visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeResponse {
    pub nodes: Vec<Vec<TreeNode>>,
    pub params: BinomialParams,
    pub price: f64,
}

/// Request for convergence analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvergenceRequest {
    pub spot: f64,
    pub strike: f64,
    pub maturity: f64,
    pub option_type: OptionType,
    pub style: OptionStyle,
    pub rate: f64,
    pub volatility: f64,
    pub dividend_yield: f64,
    pub step_values: Option<Vec<usize>>,
}

/// Response for convergence analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvergenceResponse {
    pub convergence_data: Vec<ConvergencePoint>,
}

/// Scenario for comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    pub spot: f64,
    pub strike: f64,
    pub maturity: f64,
    pub option_type: OptionType,
    pub style: OptionStyle,
    pub rate: f64,
    pub volatility: f64,
    pub dividend_yield: f64,
    pub steps: usize,
}

/// Request for scenario comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioRequest {
    pub scenarios: Vec<Scenario>,
}

/// Result for a single scenario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioResult {
    pub name: String,
    pub price: f64,
    pub delta: f64,
    pub gamma: f64,
    pub vega: f64,
    pub theta: f64,
    pub rho: f64,
}

/// Response for scenario comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioResponse {
    pub results: Vec<ScenarioResult>,
}

/// Request for model parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamsRequest {
    pub spot: f64,
    pub strike: f64,
    pub maturity: f64,
    pub rate: f64,
    pub volatility: f64,
    pub dividend_yield: f64,
    pub steps: usize,
}

/// Response for model parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamsResponse {
    pub params: BinomialParams,
}

/// Error response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
}

