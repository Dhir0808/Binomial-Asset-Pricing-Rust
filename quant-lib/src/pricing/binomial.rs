use crate::domain::{OptionParams, MarketParams};
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};

/// Binomial model parameters computed from market inputs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinomialParams {
    /// Time step (Δt)
    pub dt: f64,
    /// Up factor (u)
    pub u: f64,
    /// Down factor (d)
    pub d: f64,
    /// Risk-neutral probability (p)
    pub p: f64,
    /// Discount factor per step
    pub discount: f64,
}

impl BinomialParams {
    /// Compute binomial parameters from market inputs using the Cox-Ross-Rubinstein (CRR) model
    pub fn from_market(option: &OptionParams, market: &MarketParams) -> Result<Self> {
        let dt = option.maturity / market.steps as f64;
        
        // Cox-Ross-Rubinstein parameters
        let u = (market.volatility * dt.sqrt()).exp();
        let d = 1.0 / u;
        
        // Risk-neutral probability
        let drift = market.rate - market.dividend_yield;
        let p = ((drift * dt).exp() - d) / (u - d);
        
        // Validate risk-neutral probability
        if p < 0.0 || p > 1.0 {
            return Err(Error::InvalidBinomialParams(
                format!("Risk-neutral probability p={} is not in [0,1]. This may indicate extreme parameters.", p)
            ));
        }
        
        // Discount factor per step
        let discount = (-market.rate * dt).exp();
        
        Ok(Self { dt, u, d, p, discount })
    }
}

/// Represents a node in the binomial tree
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    /// Stock price at this node
    pub stock_price: f64,
    /// Option value at this node
    pub option_value: f64,
    /// Time step (0 = initial, N = maturity)
    pub step: usize,
    /// Index within the step (0 = most down moves)
    pub index: usize,
}

/// Full tree structure for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeStructure {
    /// All nodes in the tree, organized by step then index
    pub nodes: Vec<Vec<TreeNode>>,
    /// Binomial parameters used
    pub params: BinomialParams,
}

/// Price an option using the binomial model (returns only the price)
pub fn price_option(option: &OptionParams, market: &MarketParams) -> Result<f64> {
    // Validate inputs
    option.validate()?;
    market.validate()?;
    
    // Compute binomial parameters
    let params = BinomialParams::from_market(option, market)?;
    
    // Build terminal stock prices
    let mut stock_prices = vec![0.0; market.steps + 1];
    for j in 0..=market.steps {
        let num_up = j;
        let num_down = market.steps - j;
        stock_prices[j] = option.spot * params.u.powi(num_up as i32) * params.d.powi(num_down as i32);
    }
    
    // Calculate terminal payoffs
    let mut option_values: Vec<f64> = stock_prices.iter()
        .map(|&s| option.payoff(s))
        .collect();
    
    // Backward induction
    for step in (0..market.steps).rev() {
        for j in 0..=step {
            // For European options: discounted expected value
            let continuation_value = params.discount * 
                (params.p * option_values[j + 1] + (1.0 - params.p) * option_values[j]);
            
            option_values[j] = continuation_value;
            
            // For American options (to be implemented later):
            // let stock_price = option.spot * params.u.powi(j as i32) * params.d.powi((step - j) as i32);
            // let exercise_value = option.payoff(stock_price);
            // option_values[j] = continuation_value.max(exercise_value);
        }
    }
    
    Ok(option_values[0])
}

/// Price an option and return the full tree structure
pub fn price_option_with_tree(option: &OptionParams, market: &MarketParams) -> Result<TreeStructure> {
    // Validate inputs
    option.validate()?;
    market.validate()?;
    
    // Compute binomial parameters
    let params = BinomialParams::from_market(option, market)?;
    
    // Build the full tree of stock prices
    let mut tree_nodes = Vec::new();
    
    // Forward pass: build all stock prices
    for step in 0..=market.steps {
        let mut step_nodes = Vec::new();
        for j in 0..=step {
            let num_up = j;
            let num_down = step - j;
            let stock_price = option.spot * params.u.powi(num_up as i32) * params.d.powi(num_down as i32);
            
            let option_value = if step == market.steps {
                // Terminal payoff
                option.payoff(stock_price)
            } else {
                // Will be computed in backward pass
                0.0
            };
            
            step_nodes.push(TreeNode {
                stock_price,
                option_value,
                step,
                index: j,
            });
        }
        tree_nodes.push(step_nodes);
    }
    
    // Backward induction: compute option values
    for step in (0..market.steps).rev() {
        for j in 0..=step {
            let continuation_value = params.discount * 
                (params.p * tree_nodes[step + 1][j + 1].option_value + 
                 (1.0 - params.p) * tree_nodes[step + 1][j].option_value);
            
            tree_nodes[step][j].option_value = continuation_value;
        }
    }
    
    Ok(TreeStructure {
        nodes: tree_nodes,
        params,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{OptionType, OptionStyle};

    #[test]
    fn test_binomial_params_crr() {
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 10);
        
        let params = BinomialParams::from_market(&option, &market).unwrap();
        
        // Check u * d = 1 (CRR property)
        assert!((params.u * params.d - 1.0).abs() < 1e-10);
        
        // Check probability is in valid range
        assert!(params.p >= 0.0 && params.p <= 1.0);
    }

    #[test]
    fn test_at_the_money_call() {
        // ATM call should have positive value due to volatility
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 100);
        
        let price = price_option(&option, &market).unwrap();
        
        assert!(price > 0.0);
        // For ATM call with r=5%, σ=20%, T=1, price should be around 8-10
        assert!(price > 5.0 && price < 15.0);
    }

    #[test]
    fn test_deep_itm_call() {
        // Deep ITM call should be worth approximately spot - strike * discount
        let option = OptionParams::new(150.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 100);
        
        let price = price_option(&option, &market).unwrap();
        
        // Should be approximately 50 (intrinsic value)
        assert!(price > 45.0 && price < 55.0);
    }

    #[test]
    fn test_deep_otm_put() {
        // Deep OTM put should be worth very little
        let option = OptionParams::new(150.0, 100.0, 1.0, OptionType::Put, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 100);
        
        let price = price_option(&option, &market).unwrap();
        
        // Should be close to zero
        assert!(price < 1.0);
    }

    #[test]
    fn test_low_volatility() {
        // With very low volatility, ATM call with positive rate should have low time value
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.01, 100);
        
        let price = price_option(&option, &market).unwrap();
        
        // With very low vol and r=5%, price should be close to intrinsic value plus small time value
        assert!(price > 4.0 && price < 6.0);
    }

    #[test]
    fn test_tree_structure() {
        let option = OptionParams::new(100.0, 100.0, 1.0, OptionType::Call, OptionStyle::European);
        let market = MarketParams::without_dividends(0.05, 0.2, 3);
        
        let tree = price_option_with_tree(&option, &market).unwrap();
        
        // Check tree has correct number of steps
        assert_eq!(tree.nodes.len(), 4); // 0, 1, 2, 3
        
        // Check each step has correct number of nodes
        for (step, nodes) in tree.nodes.iter().enumerate() {
            assert_eq!(nodes.len(), step + 1);
        }
        
        // Check that root node price matches simple pricing
        let simple_price = price_option(&option, &market).unwrap();
        assert!((tree.nodes[0][0].option_value - simple_price).abs() < 1e-10);
    }
}

