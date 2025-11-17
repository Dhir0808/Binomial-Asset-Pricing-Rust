use axum::{
    extract::Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use quant_lib::{
    OptionParams, MarketParams, BinomialParams,
    price_option, price_option_with_tree,
    calculate_delta, calculate_gamma, calculate_vega, calculate_theta, calculate_rho,
    convergence_analysis,
};

use super::models::*;

/// Custom error type for API handlers
#[allow(dead_code)]
pub enum ApiError {
    ValidationError(String),
    CalculationError(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::ValidationError(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::CalculationError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = Json(ErrorResponse { error: message });
        (status, body).into_response()
    }
}

impl From<quant_lib::Error> for ApiError {
    fn from(err: quant_lib::Error) -> Self {
        ApiError::ValidationError(err.to_string())
    }
}

/// POST /api/price - Price an option
pub async fn price_option_handler(
    Json(req): Json<PricingRequest>,
) -> Result<Json<PricingResponse>, ApiError> {
    let option = OptionParams::new(
        req.spot,
        req.strike,
        req.maturity,
        req.option_type,
        req.style,
    );

    let market = MarketParams::new(
        req.rate,
        req.volatility,
        req.dividend_yield,
        req.steps,
    );

    option.validate()?;
    market.validate()?;

    let price = price_option(&option, &market)?;

    // Calculate Greeks if requested (for now, always calculate them)
    let delta = calculate_delta(&option, &market, 0.01).ok();
    let gamma = calculate_gamma(&option, &market, 0.01).ok();
    let vega = calculate_vega(&option, &market, 0.001).ok();
    let theta = calculate_theta(&option, &market, 1.0 / 365.0).ok();
    let rho = calculate_rho(&option, &market, 0.0001).ok();

    Ok(Json(PricingResponse {
        price,
        delta,
        gamma,
        vega,
        theta,
        rho,
    }))
}

/// POST /api/tree - Get tree structure
pub async fn tree_handler(
    Json(req): Json<TreeRequest>,
) -> Result<Json<TreeResponse>, ApiError> {
    if req.steps > 20 {
        return Err(ApiError::ValidationError(
            "Tree visualization is only supported for steps <= 20".to_string(),
        ));
    }

    let option = OptionParams::new(
        req.spot,
        req.strike,
        req.maturity,
        req.option_type,
        req.style,
    );

    let market = MarketParams::new(
        req.rate,
        req.volatility,
        req.dividend_yield,
        req.steps,
    );

    option.validate()?;
    market.validate()?;

    let tree = price_option_with_tree(&option, &market)?;
    let price = tree.nodes[0][0].option_value;

    Ok(Json(TreeResponse {
        nodes: tree.nodes,
        params: tree.params,
        price,
    }))
}

/// POST /api/convergence - Get convergence data
pub async fn convergence_handler(
    Json(req): Json<ConvergenceRequest>,
) -> Result<Json<ConvergenceResponse>, ApiError> {
    let option = OptionParams::new(
        req.spot,
        req.strike,
        req.maturity,
        req.option_type,
        req.style,
    );

    let market = MarketParams::new(
        req.rate,
        req.volatility,
        req.dividend_yield,
        10, // Placeholder, will be overridden
    );

    option.validate()?;

    let step_values = req.step_values.unwrap_or_else(|| {
        vec![5, 10, 20, 30, 50, 75, 100, 150, 200, 300, 500]
    });

    let convergence_data = convergence_analysis(&option, &market, &step_values)?;

    Ok(Json(ConvergenceResponse { convergence_data }))
}

/// POST /api/scenarios - Compare multiple scenarios
pub async fn scenarios_handler(
    Json(req): Json<ScenarioRequest>,
) -> Result<Json<ScenarioResponse>, ApiError> {
    if req.scenarios.is_empty() {
        return Err(ApiError::ValidationError(
            "At least one scenario is required".to_string(),
        ));
    }

    if req.scenarios.len() > 10 {
        return Err(ApiError::ValidationError(
            "Maximum 10 scenarios allowed".to_string(),
        ));
    }

    let mut results = Vec::new();

    for scenario in req.scenarios {
        let option = OptionParams::new(
            scenario.spot,
            scenario.strike,
            scenario.maturity,
            scenario.option_type,
            scenario.style,
        );

        let market = MarketParams::new(
            scenario.rate,
            scenario.volatility,
            scenario.dividend_yield,
            scenario.steps,
        );

        option.validate()?;
        market.validate()?;

        let price = price_option(&option, &market)?;
        let delta = calculate_delta(&option, &market, 0.01).unwrap_or(0.0);
        let gamma = calculate_gamma(&option, &market, 0.01).unwrap_or(0.0);
        let vega = calculate_vega(&option, &market, 0.001).unwrap_or(0.0);
        let theta = calculate_theta(&option, &market, 1.0 / 365.0).unwrap_or(0.0);
        let rho = calculate_rho(&option, &market, 0.0001).unwrap_or(0.0);

        results.push(ScenarioResult {
            name: scenario.name,
            price,
            delta,
            gamma,
            vega,
            theta,
            rho,
        });
    }

    Ok(Json(ScenarioResponse { results }))
}

/// POST /api/params - Get binomial model parameters
pub async fn params_handler(
    Json(req): Json<ParamsRequest>,
) -> Result<Json<ParamsResponse>, ApiError> {
    let option = OptionParams::new(
        req.spot,
        req.strike,
        req.maturity,
        quant_lib::OptionType::Call, // Type doesn't matter for params
        quant_lib::OptionStyle::European,
    );

    let market = MarketParams::new(
        req.rate,
        req.volatility,
        req.dividend_yield,
        req.steps,
    );

    option.validate()?;
    market.validate()?;

    let params = BinomialParams::from_market(&option, &market)?;

    Ok(Json(ParamsResponse { params }))
}

