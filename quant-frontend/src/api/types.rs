use serde::{Deserialize, Serialize};

// Re-export types from quant-lib for use in frontend
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionType {
    Call,
    Put,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionStyle {
    European,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinomialParams {
    pub dt: f64,
    pub u: f64,
    pub d: f64,
    pub p: f64,
    pub discount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    pub stock_price: f64,
    pub option_value: f64,
    pub step: usize,
    pub index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvergencePoint {
    pub steps: usize,
    pub price: f64,
}

// API Request/Response types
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingResponse {
    pub price: f64,
    pub delta: Option<f64>,
    pub gamma: Option<f64>,
    pub vega: Option<f64>,
    pub theta: Option<f64>,
    pub rho: Option<f64>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeResponse {
    pub nodes: Vec<Vec<TreeNode>>,
    pub params: BinomialParams,
    pub price: f64,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvergenceResponse {
    pub convergence_data: Vec<ConvergencePoint>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioRequest {
    pub scenarios: Vec<Scenario>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioResponse {
    pub results: Vec<ScenarioResult>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamsResponse {
    pub params: BinomialParams,
}

