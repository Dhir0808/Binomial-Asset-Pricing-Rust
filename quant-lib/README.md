# quant-lib

Core library for binomial option pricing using the Cox-Ross-Rubinstein (CRR) model.

## Features

- **Binomial option pricing**: European-style options (calls and puts)
- **Greeks calculation**: Delta, Gamma, Vega, Theta, Rho via finite differences
- **Convergence analysis**: Study price behavior as steps increase
- **Tree structure**: Full tree generation for visualization
- **Comprehensive validation**: Input parameter validation with helpful errors

## Usage

```rust
use quant_lib::{OptionParams, OptionType, OptionStyle, MarketParams, price_option};

let option = OptionParams::new(
    100.0,              // spot
    100.0,              // strike
    1.0,                // maturity (years)
    OptionType::Call,
    OptionStyle::European,
);

let market = MarketParams::without_dividends(
    0.05,               // rate (5%)
    0.2,                // volatility (20%)
    100,                // steps
);

let price = price_option(&option, &market)?;
println!("Option price: ${:.4}", price);
```

## Mathematical Model

### Cox-Ross-Rubinstein Parameters

```
Δt = T / N
u = exp(σ √Δt)
d = 1 / u
p = (exp((r-q) Δt) - d) / (u - d)
```

### Binomial Pricing

The option price is computed via backward induction:

```
V[n][j] = discount * [p * V[n+1][j+1] + (1-p) * V[n+1][j]]
```

Where `discount = exp(-r * Δt)`.

## Tests

Run the comprehensive test suite:

```bash
cargo test
```

Tests include:
- Input validation
- CRR parameter computation
- Pricing for various option configurations
- Greeks calculations
- Convergence analysis

