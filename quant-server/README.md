# quant-server

REST API server for binomial option pricing.

## Running the Server

```bash
cargo run --package quant-server
```

Server listens on `http://localhost:3000`.

## API Endpoints

### Health Check

```
GET /health
```

Returns: `OK`

### Root

```
GET /
```

Returns: API documentation

### Price Option

```
POST /api/price
```

Request body:
```json
{
  "spot": 100.0,
  "strike": 100.0,
  "maturity": 1.0,
  "option_type": "Call",
  "style": "European",
  "rate": 0.05,
  "volatility": 0.2,
  "dividend_yield": 0.0,
  "steps": 100
}
```

Response:
```json
{
  "price": 10.4513,
  "delta": 0.6368,
  "gamma": 0.018743,
  "vega": 37.4869,
  "theta": -6.4130,
  "rho": 53.3952
}
```

### Get Tree Structure

```
POST /api/tree
```

Request body: Same as `/api/price` but with `steps <= 20`

Response:
```json
{
  "nodes": [[...], [...]],
  "params": {
    "dt": 0.2,
    "u": 1.1052,
    "d": 0.9048,
    "p": 0.5251,
    "discount": 0.9900
  },
  "price": 10.4513
}
```

### Convergence Analysis

```
POST /api/convergence
```

Request body:
```json
{
  "spot": 100.0,
  "strike": 100.0,
  "maturity": 1.0,
  "option_type": "Call",
  "style": "European",
  "rate": 0.05,
  "volatility": 0.2,
  "dividend_yield": 0.0,
  "step_values": [10, 20, 50, 100, 200]
}
```

Response:
```json
{
  "convergence_data": [
    {"steps": 10, "price": 10.3421},
    {"steps": 20, "price": 10.4201},
    ...
  ]
}
```

### Compare Scenarios

```
POST /api/scenarios
```

Request body:
```json
{
  "scenarios": [
    {
      "name": "Base Case",
      "spot": 100.0,
      "strike": 100.0,
      ...
    },
    {
      "name": "High Vol",
      "spot": 100.0,
      "strike": 100.0,
      "volatility": 0.3,
      ...
    }
  ]
}
```

Response:
```json
{
  "results": [
    {
      "name": "Base Case",
      "price": 10.4513,
      "delta": 0.6368,
      ...
    },
    ...
  ]
}
```

### Get Model Parameters

```
POST /api/params
```

Request body:
```json
{
  "spot": 100.0,
  "strike": 100.0,
  "maturity": 1.0,
  "rate": 0.05,
  "volatility": 0.2,
  "dividend_yield": 0.0,
  "steps": 100
}
```

Response:
```json
{
  "params": {
    "dt": 0.01,
    "u": 1.0202,
    "d": 0.9802,
    "p": 0.5123,
    "discount": 0.9995
  }
}
```

## Testing

### Integration Tests

The server includes comprehensive integration tests. To run them:

1. Start the server:
   ```bash
   cargo run --package quant-server
   ```

2. Run tests in another terminal:
   ```bash
   cargo test --package quant-server --test api_tests -- --ignored
   ```

## Error Handling

All endpoints return appropriate HTTP status codes:
- `200 OK`: Success
- `400 Bad Request`: Invalid input parameters
- `500 Internal Server Error`: Calculation errors

Error responses:
```json
{
  "error": "Invalid spot price: -100. Must be positive."
}
```

## CORS

CORS is enabled for all origins to allow the frontend to connect.

