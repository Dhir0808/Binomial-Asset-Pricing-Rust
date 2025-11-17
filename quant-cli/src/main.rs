use clap::{Parser, ValueEnum};
use quant_lib::{
    OptionParams, OptionType, OptionStyle, MarketParams,
    price_option, price_option_with_tree,
    calculate_delta, calculate_gamma, calculate_vega, calculate_theta, calculate_rho,
    convergence_analysis,
};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliOptionType {
    Call,
    Put,
}

impl From<CliOptionType> for OptionType {
    fn from(cli_type: CliOptionType) -> Self {
        match cli_type {
            CliOptionType::Call => OptionType::Call,
            CliOptionType::Put => OptionType::Put,
        }
    }
}

#[derive(Parser, Debug)]
#[command(name = "quant-cli")]
#[command(about = "Binomial option pricing calculator", long_about = None)]
struct Args {
    /// Spot price of the underlying asset
    #[arg(short = 'S', long, default_value = "100.0")]
    spot: f64,

    /// Strike price
    #[arg(short = 'K', long, default_value = "100.0")]
    strike: f64,

    /// Time to maturity in years
    #[arg(short = 'T', long, default_value = "1.0")]
    maturity: f64,

    /// Risk-free interest rate (annualized)
    #[arg(short = 'r', long, default_value = "0.05")]
    rate: f64,

    /// Volatility (annualized)
    #[arg(short = 'v', long, default_value = "0.2")]
    volatility: f64,

    /// Dividend yield (annualized)
    #[arg(short = 'q', long, default_value = "0.0")]
    dividend: f64,

    /// Number of steps in the binomial tree
    #[arg(short = 'n', long, default_value = "100")]
    steps: usize,

    /// Option type: call or put
    #[arg(short = 't', long, value_enum, default_value = "call")]
    option_type: CliOptionType,

    /// Calculate Greeks (delta, gamma, vega, theta, rho)
    #[arg(short = 'g', long)]
    greeks: bool,

    /// Show convergence analysis
    #[arg(short = 'c', long)]
    convergence: bool,

    /// Show tree structure (only for small N)
    #[arg(long)]
    tree: bool,

    /// Output format: text or json
    #[arg(short = 'f', long, default_value = "text")]
    format: String,
}

fn main() {
    let args = Args::parse();

    // Create option parameters
    let option = OptionParams::new(
        args.spot,
        args.strike,
        args.maturity,
        args.option_type.into(),
        OptionStyle::European,
    );

    // Create market parameters
    let market = MarketParams::new(
        args.rate,
        args.volatility,
        args.dividend,
        args.steps,
    );

    // Validate inputs
    if let Err(e) = option.validate() {
        eprintln!("Error: Invalid option parameters: {}", e);
        std::process::exit(1);
    }

    if let Err(e) = market.validate() {
        eprintln!("Error: Invalid market parameters: {}", e);
        std::process::exit(1);
    }

    // Calculate option price
    let price = match price_option(&option, &market) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error calculating option price: {}", e);
            std::process::exit(1);
        }
    };

    if args.format == "json" {
        output_json(&args, &option, &market, price);
    } else {
        output_text(&args, &option, &market, price);
    }
}

fn output_text(args: &Args, option: &OptionParams, market: &MarketParams, price: f64) {
    println!("╔════════════════════════════════════════════════════════╗");
    println!("║         Binomial Option Pricing Calculator            ║");
    println!("╚════════════════════════════════════════════════════════╝");
    println!();
    
    println!("Option Parameters:");
    println!("  Spot Price (S):        ${:.2}", option.spot);
    println!("  Strike Price (K):      ${:.2}", option.strike);
    println!("  Maturity (T):          {:.2} years", option.maturity);
    println!("  Option Type:           {:?}", option.option_type);
    println!("  Style:                 {:?}", option.style);
    println!();
    
    println!("Market Parameters:");
    println!("  Risk-free Rate (r):    {:.2}%", market.rate * 100.0);
    println!("  Volatility (σ):        {:.2}%", market.volatility * 100.0);
    println!("  Dividend Yield (q):    {:.2}%", market.dividend_yield * 100.0);
    println!("  Steps (N):             {}", market.steps);
    println!();
    
    println!("═══════════════════════════════════════════════════════");
    println!("  OPTION PRICE:          ${:.4}", price);
    println!("═══════════════════════════════════════════════════════");
    println!();

    if args.greeks {
        println!("Greeks:");
        
        let delta = calculate_delta(option, market, 0.01).unwrap_or(0.0);
        let gamma = calculate_gamma(option, market, 0.01).unwrap_or(0.0);
        let vega = calculate_vega(option, market, 0.001).unwrap_or(0.0);
        let theta = calculate_theta(option, market, 1.0 / 365.0).unwrap_or(0.0);
        let rho = calculate_rho(option, market, 0.0001).unwrap_or(0.0);
        
        println!("  Delta (Δ):             {:.4}", delta);
        println!("  Gamma (Γ):             {:.6}", gamma);
        println!("  Vega (ν):              {:.4}", vega);
        println!("  Theta (Θ):             {:.4}", theta);
        println!("  Rho (ρ):               {:.4}", rho);
        println!();
    }

    if args.convergence {
        println!("Convergence Analysis:");
        let step_values = vec![5, 10, 20, 50, 100, 200, 500];
        match convergence_analysis(option, market, &step_values) {
            Ok(results) => {
                println!("  Steps │ Price");
                println!("  ──────┼────────────");
                for point in results {
                    println!("  {:5} │ ${:.6}", point.steps, point.price);
                }
            }
            Err(e) => eprintln!("Error in convergence analysis: {}", e),
        }
        println!();
    }

    if args.tree && market.steps <= 10 {
        println!("Binomial Tree:");
        match price_option_with_tree(option, market) {
            Ok(tree) => {
                println!("  Parameters:");
                println!("    dt:       {:.6}", tree.params.dt);
                println!("    u:        {:.6}", tree.params.u);
                println!("    d:        {:.6}", tree.params.d);
                println!("    p:        {:.6}", tree.params.p);
                println!("    discount: {:.6}", tree.params.discount);
                println!();
                
                println!("  Tree Structure (Stock Price / Option Value):");
                for (step, nodes) in tree.nodes.iter().enumerate() {
                    print!("    Step {}: ", step);
                    for node in nodes {
                        print!("[S:{:.2}/V:{:.2}] ", node.stock_price, node.option_value);
                    }
                    println!();
                }
            }
            Err(e) => eprintln!("Error building tree: {}", e),
        }
    } else if args.tree {
        println!("Tree visualization is only available for N ≤ 10 steps.");
        println!("Current steps: {}", market.steps);
    }
}

fn output_json(args: &Args, option: &OptionParams, market: &MarketParams, price: f64) {
    let mut output = serde_json::json!({
        "option": {
            "spot": option.spot,
            "strike": option.strike,
            "maturity": option.maturity,
            "type": format!("{:?}", option.option_type),
            "style": format!("{:?}", option.style),
        },
        "market": {
            "rate": market.rate,
            "volatility": market.volatility,
            "dividend_yield": market.dividend_yield,
            "steps": market.steps,
        },
        "price": price,
    });

    if args.greeks {
        let delta = calculate_delta(option, market, 0.01).unwrap_or(0.0);
        let gamma = calculate_gamma(option, market, 0.01).unwrap_or(0.0);
        let vega = calculate_vega(option, market, 0.001).unwrap_or(0.0);
        let theta = calculate_theta(option, market, 1.0 / 365.0).unwrap_or(0.0);
        let rho = calculate_rho(option, market, 0.0001).unwrap_or(0.0);
        
        output["greeks"] = serde_json::json!({
            "delta": delta,
            "gamma": gamma,
            "vega": vega,
            "theta": theta,
            "rho": rho,
        });
    }

    if args.convergence {
        let step_values = vec![5, 10, 20, 50, 100, 200, 500];
        if let Ok(results) = convergence_analysis(option, market, &step_values) {
            output["convergence"] = serde_json::to_value(results).unwrap();
        }
    }

    if args.tree && market.steps <= 10 {
        if let Ok(tree) = price_option_with_tree(option, market) {
            output["tree"] = serde_json::to_value(tree).unwrap();
        }
    }

    println!("{}", serde_json::to_string_pretty(&output).unwrap());
}
