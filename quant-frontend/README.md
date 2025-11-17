# quant-frontend

Interactive web dashboard for binomial option pricing, built with Leptos and compiled to WebAssembly.

## Features

- **Input Panel**: Configure all option and market parameters
- **Price Display**: Real-time option valuation with all Greeks
- **Technical Panel**: Shows computed binomial parameters (u, d, p, Δt)
- **Tree Visualizer**: Interactive binomial tree with slider navigation
- **Convergence Chart**: Visual analysis of price vs. step count
- **Scenario Comparison**: Compare multiple scenarios side-by-side

## Building

### Prerequisites

1. Install wasm-bindgen-cli:
   ```bash
   cargo install wasm-bindgen-cli
   ```

2. Add WebAssembly target:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

### Build Script

```bash
./build.sh
```

This will:
1. Build the WASM module
2. Generate JavaScript bindings
3. Output to `public/pkg/`

## Running

### Start the Backend

In one terminal:
```bash
cd ..
cargo run --package quant-server
```

### Serve the Frontend

In another terminal:

**Option A - Python:**
```bash
cd public
python3 -m http.server 8080
```

**Option B - miniserve (recommended):**
```bash
cargo install miniserve
miniserve public --port 8080
```

**Option C - simple-http-server:**
```bash
cargo install simple-http-server
simple-http-server public -p 8080
```

### Access

Open your browser to: `http://localhost:8080`

## Architecture

### Components

- `App`: Main application component with meta tags
- `Dashboard`: Main layout with grid system
- `InputPanel`: Form for all parameters with validation
- `GreeksDisplay`: Grid of Greek values
- `TechnicalPanel`: Binomial parameters display
- `TreeVisualizer`: Interactive tree with slider
- `ConvergenceChart`: Table and visual chart
- `ScenarioTable`: Scenario comparison table

### API Client

The `api` module provides async functions to call the backend:
- `price_option()`
- `get_tree()`
- `get_convergence()`
- `compare_scenarios()`
- `get_params()`

### Styling

- TailwindCSS via CDN for utility classes
- Custom CSS in `public/style.css` for animations and polish
- Responsive design with mobile support

## Development

### Live Reloading

For development, use `trunk`:

```bash
cargo install trunk
trunk serve
```

This provides live reload and better DX.

### Production Build

The `build.sh` script creates an optimized release build.

## Browser Compatibility

- Chrome/Edge 90+
- Firefox 89+
- Safari 15+

All modern browsers with WebAssembly support.

