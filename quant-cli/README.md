# quant-cli

Command-line interface for binomial option pricing.

## Installation

```bash
cargo install --path .
```

Or run directly:

```bash
cargo run --package quant-cli -- [OPTIONS]
```

## Usage

### Basic Pricing

```bash
quant-cli -S 100 -K 100 -T 1 -r 0.05 -v 0.2 -n 100 -t call
```

### With Greeks

```bash
quant-cli -S 100 -K 100 -T 1 -r 0.05 -v 0.2 -n 100 -t call -g
```

### Show Tree (small N only)

```bash
quant-cli -S 100 -K 100 -T 1 -r 0.05 -v 0.2 -n 5 -t call --tree
```

### Convergence Analysis

```bash
quant-cli -S 100 -K 100 -T 1 -r 0.05 -v 0.2 -t call -c
```

### JSON Output

```bash
quant-cli -S 100 -K 100 -T 1 -r 0.05 -v 0.2 -n 100 -t call -g -f json
```

## Options

- `-S, --spot`: Spot price (default: 100.0)
- `-K, --strike`: Strike price (default: 100.0)
- `-T, --maturity`: Time to maturity in years (default: 1.0)
- `-r, --rate`: Risk-free rate (default: 0.05)
- `-v, --volatility`: Volatility (default: 0.2)
- `-q, --dividend`: Dividend yield (default: 0.0)
- `-n, --steps`: Number of steps (default: 100)
- `-t, --option-type`: call or put (default: call)
- `-g, --greeks`: Calculate Greeks
- `-c, --convergence`: Show convergence analysis
- `--tree`: Show tree structure (N ≤ 10)
- `-f, --format`: Output format: text or json (default: text)

## Examples

**Deep in-the-money call:**
```bash
quant-cli -S 150 -K 100 -T 1 -r 0.05 -v 0.2 -n 100 -t call
```

**Out-of-the-money put:**
```bash
quant-cli -S 100 -K 80 -T 1 -r 0.05 -v 0.2 -n 100 -t put -g
```

**High volatility scenario:**
```bash
quant-cli -S 100 -K 100 -T 1 -r 0.05 -v 0.5 -n 100 -t call -g
```

