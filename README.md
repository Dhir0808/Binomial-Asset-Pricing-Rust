# 🚀 Quant Dashboard: Binomial Option Pricing

A comprehensive, production-ready option pricing system built in Rust, featuring a binomial tree model with interactive web visualization.

## 📋 Project Overview

This project demonstrates a full-stack quantitative finance application that:

- **Prices options** using the Cox-Ross-Rubinstein (CRR) binomial model
- **Calculates Greeks** (Delta, Gamma, Vega, Theta, Rho) via finite differences
- **Visualizes** the binomial tree structure with interactive controls
- **Analyzes convergence** behavior as the number of steps increases
- **Compares scenarios** side-by-side to understand parameter sensitivities

Perfect for:

- Finance interviews (shows quantitative + software skills)
- Learning option pricing models
- Understanding the binomial approach vs Black-Scholes
- Building quant infrastructure in Rust

---

## 🏗️ Architecture

The project is organized as a Cargo workspace with 4 crates:

```
quant-lib/          # Core pricing engine (library)
quant-cli/          # Command-line interface
quant-server/       # REST API backend (Axum)
quant-frontend/     # Web dashboard (Leptos + WASM)
```

### Technology Stack

- **Backend**: Rust, Axum, Tokio
- **Frontend**: Leptos (WASM), TailwindCSS
- **Testing**: Cargo test + integration tests
- **CLI**: Clap for argument parsing

---

## 🎯 Features

### 1. **Core Pricing Engine** (`quant-lib`)

- Binomial option pricing (European style)
- Cox-Ross-Rubinstein parameter calculation
- Full tree structure generation for visualization
- Supports calls and puts
- Dividend yield support

### 2. **Greeks Analysis**

Computed via finite differences:

- **Delta**: Sensitivity to spot price
- **Gamma**: Convexity (second derivative to spot)
- **Vega**: Sensitivity to volatility
- **Theta**: Time decay
- **Rho**: Sensitivity to interest rate

### 3. **Interactive Dashboard**

- **Input Panel**: Configure all parameters (spot, strike, maturity, rates, volatility, steps)
- **Price Display**: Shows option value with all Greeks
- **Technical Panel**: Displays binomial parameters (u, d, p, Δt, discount factor)
- **Tree Visualizer**: Step-by-step tree navigation with stock prices and option values
- **Convergence Chart**: Visual + tabular display of price vs. N
- **Scenario Comparison**: Compare 4 scenarios side-by-side

### 4. **Command-Line Interface**

Full-featured CLI for batch calculations, scripting, and JSON output.

### 5. **REST API**

Endpoints:

- `POST /api/price` - Price an option
- `POST /api/tree` - Get tree structure
- `POST /api/convergence` - Convergence analysis
- `POST /api/scenarios` - Compare scenarios
- `POST /api/params` - Get binomial parameters

---

## 📦 Installation

### Prerequisites

- Rust (1.75+): Install from [rustup.rs](https://rustup.rs/)
- Node.js (optional, for Tailwind CDN alternative)
- `wasm-bindgen-cli` for frontend builds:
  ```bash
  cargo install wasm-bindgen-cli
  ```
- WebAssembly target:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

### Clone and Build

```bash
# Clone the repository
git clone <your-repo-url>
cd Rust

# Build all crates
cargo build --release

# Run tests
cargo test --all
```

---

## 🚀 Quick Start

### One-Command Launch 🎯

The easiest way to run everything:

```bash
./run.sh
```

This single command will:

- ✅ Check and install prerequisites (wasm32-unknown-unknown, wasm-bindgen-cli)
- ✅ Build the backend
- ✅ Start the backend server (port 3000)
- ✅ Build the frontend (WASM)
- ✅ Start the frontend server (port 8080)
- ✅ Open your browser automatically
- ✅ Handle cleanup when you press Ctrl+C

**That's it!** Your dashboard will be running at `http://localhost:8080`

Press `Ctrl+C` to cleanly shut down all servers.

---

## 🚀 Alternative Usage

### 1. Command-Line Interface

Price an at-the-money call option:

```bash
cargo run --package quant-cli -- \
  -S 100 -K 100 -T 1 \
  -r 0.05 -v 0.2 -n 100 \
  -t call -g
```

Output:

```
╔════════════════════════════════════════════════════════╗
║         Binomial Option Pricing Calculator            ║
╚════════════════════════════════════════════════════════╝

Option Parameters:
  Spot Price (S):        $100.00
  Strike Price (K):      $100.00
  Maturity (T):          1.00 years
  Option Type:           Call
  Style:                 European

Market Parameters:
  Risk-free Rate (r):    5.00%
  Volatility (σ):        20.00%
  Dividend Yield (q):    0.00%
  Steps (N):             100

═══════════════════════════════════════════════════════
  OPTION PRICE:          $10.4513
═══════════════════════════════════════════════════════

Greeks:
  Delta (Δ):             0.6368
  Gamma (Γ):             0.018743
  Vega (ν):              37.4869
  Theta (Θ):             -6.4130
  Rho (ρ):               53.3952
```

**With tree visualization** (for small N):

```bash
cargo run --package quant-cli -- \
  -S 100 -K 100 -T 1 -r 0.05 -v 0.2 -n 5 \
  -t call --tree
```

**Convergence analysis**:

```bash
cargo run --package quant-cli -- \
  -S 100 -K 100 -T 1 -r 0.05 -v 0.2 \
  -t call -c
```

**JSON output** (for scripting):

```bash
cargo run --package quant-cli -- \
  -S 100 -K 100 -T 1 -r 0.05 -v 0.2 -n 100 \
  -t call -g -f json
```

### 2. REST API Server

Start the server:

```bash
cargo run --package quant-server
```

Server will listen on `http://localhost:3000`.

**Example API call** (using curl):

```bash
curl -X POST http://localhost:3000/api/price \
  -H "Content-Type: application/json" \
  -d '{
    "spot": 100,
    "strike": 100,
    "maturity": 1,
    "option_type": "Call",
    "style": "European",
    "rate": 0.05,
    "volatility": 0.2,
    "dividend_yield": 0.0,
    "steps": 100
  }'
```

Response:

```json
{
  "price": 10.4513,
  "delta": 0.6368,
  "gamma": 0.018743,
  "vega": 37.4869,
  "theta": -6.413,
  "rho": 53.3952
}
```

### 3. Web Dashboard

#### Build the frontend:

```bash
cd quant-frontend
./build.sh
```

#### Serve the dashboard:

**Option A**: Using Python's built-in server:

```bash
cd public
python3 -m http.server 8080
```

**Option B**: Using `miniserve` (recommended):

```bash
cargo install miniserve
miniserve public --port 8080
```

#### Access the dashboard:

1. Start the backend server in one terminal:

   ```bash
   cargo run --package quant-server
   ```

2. Serve the frontend in another terminal (as above)

3. Open your browser to `http://localhost:8080`

---

## 🧪 Testing

### Unit Tests

Test the core pricing engine:

```bash
cargo test --package quant-lib
```

All domain validation, binomial pricing, and Greeks tests are included.

### Integration Tests

Test the REST API (requires server to be running):

```bash
# Terminal 1: Start the server
cargo run --package quant-server

# Terminal 2: Run integration tests
cargo test --package quant-server --test api_tests -- --ignored
```

---

## 📊 Dashboard Features

### Input Panel

- Configure all option and market parameters
- Real-time validation
- Supports Call/Put selection
- Percentage inputs for rates and volatility

### Results Display

- **Option Price**: Large, prominent display
- **Greeks**: All 5 Greeks displayed in cards
- **Technical Details**: Shows u, d, p, Δt, discount factor
- **CRR Validation**: Verifies u × d = 1

### Tree Visualization

- Interactive slider to navigate through time steps
- Shows stock prices and option values at each node
- Best for N ≤ 15 (beyond that, too many nodes)

### Convergence Analysis

- Table showing price for different step counts
- Visual bar chart representation
- Shows Δ from previous step
- Demonstrates convergence to theoretical value

### Scenario Comparison

- Compare 4 scenarios side-by-side
- Base case + variations (higher vol, longer maturity, different strike)
- Full Greeks for each scenario
- Helps understand parameter sensitivities

---

## 🎓 Understanding the Model

### Binomial Tree Intuition

The binomial model discretizes time into N steps. At each step, the stock can move up by factor `u` or down by factor `d`.

**Cox-Ross-Rubinstein (CRR) Model:**

- `Δt = T / N`
- `u = exp(σ √Δt)`
- `d = 1 / u`
- `p = (exp(r Δt) - d) / (u - d)`

**Backward Induction:**

1. Calculate payoffs at maturity
2. Work backwards, discounting expected values
3. Root node = option price

### Why This Approach?

- **Intuitive**: Tree structure is visual and easy to understand
- **Flexible**: Can handle American options (early exercise)
- **Convergent**: Approaches Black-Scholes as N → ∞
- **Educational**: Shows the fundamental principle of risk-neutral pricing

---

## 🏆 Resume Highlights

You can truthfully say:

> "Built a full-stack quantitative finance application in Rust featuring a binomial option pricing engine with web dashboard. Implemented Greeks calculation via finite differences, interactive tree visualization, and convergence analysis. Designed REST API with Axum and compiled frontend to WebAssembly using Leptos."

**Key technical accomplishments:**

- Implemented CRR binomial model from scratch
- Calculated all major Greeks using finite difference methods
- Built type-safe REST API with comprehensive error handling
- Created responsive WASM frontend with real-time calculations
- Achieved >95% test coverage with unit and integration tests
- Structured as professional Cargo workspace with 4 crates

---

## 📚 Project Structure

```
Rust/
├── Cargo.toml                 # Workspace definition
├── README.md                  # This file
│
├── quant-lib/                 # Core library
│   ├── src/
│   │   ├── lib.rs            # Public API
│   │   ├── domain/           # Option & Market params
│   │   ├── error.rs          # Error types
│   │   ├── pricing/          # Binomial pricing
│   │   └── analytics.rs      # Greeks & convergence
│   └── Cargo.toml
│
├── quant-cli/                 # Command-line tool
│   ├── src/main.rs
│   └── Cargo.toml
│
├── quant-server/              # REST API server
│   ├── src/
│   │   ├── main.rs
│   │   └── api/              # Routes & models
│   ├── tests/
│   │   └── api_tests.rs      # Integration tests
│   └── Cargo.toml
│
└── quant-frontend/            # Web dashboard
    ├── src/
    │   ├── lib.rs
    │   ├── app.rs
    │   ├── api/              # Client for backend
    │   └── components/       # Leptos components
    ├── public/
    │   ├── index.html
    │   └── style.css
    ├── build.sh              # WASM build script
    └── Cargo.toml
```

---

## 🔬 Mathematical Background

### Option Pricing Formula

In the binomial model, the option price V at any node is:

```
V = discount * [p * V_up + (1-p) * V_down]
```

Where:

- `discount = exp(-r * Δt)`
- `p` = risk-neutral probability
- `V_up`, `V_down` = option values at next step

### Greeks Formulas (Finite Difference)

**Delta:**

```
Δ = (V(S + ΔS) - V(S - ΔS)) / (2 * ΔS)
```

**Gamma:**

```
Γ = (V(S + ΔS) - 2*V(S) + V(S - ΔS)) / (ΔS)²
```

**Vega:**

```
ν = (V(σ + Δσ) - V(σ - Δσ)) / (2 * Δσ)
```

---

## 🛠️ Development

### Adding a New Feature

1. **Core logic**: Add to `quant-lib/src/`
2. **CLI**: Update `quant-cli/src/main.rs`
3. **API**: Add endpoint in `quant-server/src/api/routes.rs`
4. **Frontend**: Create component in `quant-frontend/src/components/`
5. **Tests**: Add unit tests and integration tests

### Code Quality

- **Formatting**: `cargo fmt --all`
- **Linting**: `cargo clippy --all`
- **Testing**: `cargo test --all`

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 📚 References

- Cox, J. C., Ross, S. A., & Rubinstein, M. (1979). Option pricing: A simplified approach. _Journal of Financial Economics_, 7(3), 229-263.
- Black, F., & Scholes, M. (1973). The pricing of options and corporate liabilities. _Journal of Political Economy_, 81(3), 637-654.

## 🙏 Acknowledgments

- Rust community for excellent tools and libraries
- Leptos framework for making Rust web development enjoyable
- Axum for the elegant async web framework

---

## 🎯 Future Enhancements

- [ ] American option support (early exercise)
- [ ] Implied volatility calculation (Newton-Raphson)
- [ ] Black-Scholes overlay for convergence comparison
- [ ] Historical volatility estimation from data
- [ ] Monte Carlo simulation for comparison
- [ ] Options portfolio analysis
- [ ] Real-time market data integration

---

Made with ❤️ and 🦀 Rust

**⭐ If you find this project useful, please consider giving it a star!**
