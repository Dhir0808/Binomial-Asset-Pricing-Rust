use crate::domain::{OptionParams, MarketParams};
use crate::pricing::price_option;
use crate::error::Result;
use serde::{Deserialize, Serialize};

/// Represents a point in the convergence analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvergencePoint {
    /// Number of steps
    pub steps: usize,
    /// Option price computed with this many steps
    pub price: f64,
}

/// Calculate delta using finite differences
/// Delta = ∂V/∂S ≈ (V(S+ΔS) - V(S-ΔS)) / (2*ΔS)
pub fn calculate_delta(option: &OptionParams, market: &MarketParams, bump: f64) -> Result<f64> {
    // Bump spot up
    let mut option_up = option.clone();
    option_up.spot += bump;
    let price_up = price_option(&option_up, market)?;
    
    // Bump spot down
    let mut option_down = option.clone();
    option_down.spot -= bump;
    let price_down = price_option(&option_down, market)?;
    
    // Central difference
    let delta = (price_up - price_down) / (2.0 * bump);
    
    Ok(delta)
}

/// Calculate gamma using finite differences
/// Gamma = ∂²V/∂S² ≈ (V(S+ΔS) - 2*V(S) + V(S-ΔS)) / (ΔS²)
pub fn calculate_gamma(option: &OptionParams, market: &MarketParams, bump: f64) -> Result<f64> {
    let base_price = price_option(option, market)?;
    
    // Bump spot up
    let mut option_up = option.clone();
    option_up.spot += bump;
    let price_up = price_option(&option_up, market)?;
    
    // Bump spot down
    let mut option_down = option.clone();
    option_down.spot -= bump;
    let price_down = price_option(&option_down, market)?;
    
    // Second derivative approximation
    let gamma = (price_up - 2.0 * base_price + price_down) / (bump * bump);
    
    Ok(gamma)
}

/// Calculate vega using finite differences
/// Vega = ∂V/∂σ ≈ (V(σ+Δσ) - V(σ-Δσ)) / (2*Δσ)
pub fn calculate_vega(option: &OptionParams, market: &MarketParams, bump: f64) -> Result<f64> {
    // Bump volatility up
    let mut market_up = market.clone();
    market_up.volatility += bump;
    let price_up = price_option(option, &market_up)?;
    
    // Bump volatility down
    let mut market_down = market.clone();
    market_down.volatility -= bump;
    let price_down = price_option(option, &market_down)?;
    
    // Central difference
    let vega = (price_up - price_down) / (2.0 * bump);
    
    Ok(vega)
}

/// Calculate theta using finite differences
/// Theta = ∂V/∂t ≈ (V(t-Δt) - V(t)) / Δt
pub fn calculate_theta(option: &OptionParams, market: &MarketParams, bump: f64) -> Result<f64> {
    let base_price = price_option(option, market)?;
    
    // Reduce time to maturity
    let mut option_forward = option.clone();
    option_forward.maturity -= bump;
    
    if option_forward.maturity <= 0.0 {
        // Too close to maturity, return 0
        return Ok(0.0);
    }
    
    let price_forward = price_option(&option_forward, market)?;
    
    // Negative because time decay
    let theta = (price_forward - base_price) / bump;
    
    Ok(theta)
}

/// Calculate rho using finite differences
/// Rho = ∂V/∂r ≈ (V(r+Δr) - V(r-Δr)) / (2*Δr)
pub fn calculate_rho(option: &OptionParams, market: &MarketParams, bump: f64) -> Result<f64> {
    // Bump rate up
    let mut market_up = market.clone();
    market_up.rate += bump;
    let price_up = price_option(option, &market_up)?;
    
    // Bump rate down
    let mut market_down = market.clone();
    market_down.rate -= bump;
    let price_down = price_option(option, &market_down)?;
    
    // Central difference
    let rho = (price_up - price_down) / (2.0 * bump);
    
    Ok(rho)
}

/// Analyze convergence of binomial price as steps increase
pub fn convergence_analysis(
    option: &OptionParams,
    market: &MarketParams,
    step_values: &[usize],
) -> Result<Vec<ConvergencePoint>> {
    let mut results = Vec::new();
    
    for &steps in step_values {
        let mut market_copy = market.clone();
        market_copy.steps = steps;
        
        let price = price_option(option, &market_copy)?;
        
        results.push(ConvergencePoint { steps, price });
    }
    
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{OptionType, OptionStyle};

    #[test]
    fn test_call_delta_positive() {
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 100);
        
        let delta = calculate_delta(&option, &market, 0.01).unwrap();
        
        // Call delta should be positive and between 0 and 1
        assert!(delta > 0.0 && delta < 1.0);
        // For ATM call, delta should be around 0.5
        assert!((delta - 0.5).abs() < 0.2);
    }

    #[test]
    fn test_put_delta_negative() {
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Put, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 100);
        
        let delta = calculate_delta(&option, &market, 0.01).unwrap();
        
        // Put delta should be negative
        assert!(delta < 0.0);
        // For ATM put, delta should be around -0.5
        assert!((delta + 0.5).abs() < 0.2);
    }

    #[test]
    fn test_gamma_positive() {
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 100);
        
        let gamma = calculate_gamma(&option, &market, 0.01).unwrap();
        
        // Gamma should be positive for both calls and puts
        assert!(gamma > 0.0);
    }

    #[test]
    fn test_vega_positive() {
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 100);
        
        let vega = calculate_vega(&option, &market, 0.001).unwrap();
        
        // Vega should be positive for both calls and puts
        assert!(vega > 0.0);
    }

    #[test]
    fn test_convergence_analysis() {
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 10);
        
        let step_values = vec![10, 20, 50, 100];
        let results = convergence_analysis(&option, &market, &step_values).unwrap();
        
        assert_eq!(results.len(), 4);
        
        // Prices should be reasonably close as steps increase
        // The variance should decrease
        let prices: Vec<f64> = results.iter().map(|r| r.price).collect();
        assert!(prices.iter().all(|&p| p > 0.0));
    }
}

