use serde_json::json;

// These tests require the server to be running
// Run with: cargo test --test api_tests -- --ignored

#[tokio::test]
#[ignore]
async fn test_health_endpoint() {
    let client = reqwest::Client::new();
    let response = client
        .get("http://localhost:3000/health")
        .send()
        .await
        .expect("Failed to send request");

    assert!(response.status().is_success());
    let body = response.text().await.expect("Failed to read body");
    assert_eq!(body, "OK");
}

#[tokio::test]
#[ignore]
async fn test_price_option_call() {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "spot": 100.0,
        "strike": 100.0,
        "maturity": 1.0,
        "option_type": "Call",
        "style": "European",
        "rate": 0.05,
        "volatility": 0.2,
        "dividend_yield": 0.0,
        "steps": 50
    });

    let response = client
        .post("http://localhost:3000/api/price")
        .json(&request_body)
        .send()
        .await
        .expect("Failed to send request");

    assert!(response.status().is_success());
    
    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    
    assert!(body["price"].is_number());
    let price = body["price"].as_f64().unwrap();
    assert!(price > 0.0);
    assert!(price < 100.0); // Sanity check

    // Check Greeks are present
    assert!(body["delta"].is_number());
    assert!(body["gamma"].is_number());
    assert!(body["vega"].is_number());
}

#[tokio::test]
#[ignore]
async fn test_price_option_put() {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "spot": 100.0,
        "strike": 100.0,
        "maturity": 1.0,
        "option_type": "Put",
        "style": "European",
        "rate": 0.05,
        "volatility": 0.2,
        "dividend_yield": 0.0,
        "steps": 50
    });

    let response = client
        .post("http://localhost:3000/api/price")
        .json(&request_body)
        .send()
        .await
        .expect("Failed to send request");

    assert!(response.status().is_success());
    
    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let price = body["price"].as_f64().unwrap();
    assert!(price > 0.0);
}

#[tokio::test]
#[ignore]
async fn test_tree_endpoint() {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "spot": 100.0,
        "strike": 100.0,
        "maturity": 1.0,
        "option_type": "Call",
        "style": "European",
        "rate": 0.05,
        "volatility": 0.2,
        "dividend_yield": 0.0,
        "steps": 5
    });

    let response = client
        .post("http://localhost:3000/api/tree")
        .json(&request_body)
        .send()
        .await
        .expect("Failed to send request");

    assert!(response.status().is_success());
    
    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    
    assert!(body["nodes"].is_array());
    assert!(body["params"].is_object());
    assert!(body["price"].is_number());
    
    let nodes = body["nodes"].as_array().unwrap();
    assert_eq!(nodes.len(), 6); // 0 to 5 inclusive
}

#[tokio::test]
#[ignore]
async fn test_tree_too_many_steps() {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "spot": 100.0,
        "strike": 100.0,
        "maturity": 1.0,
        "option_type": "Call",
        "style": "European",
        "rate": 0.05,
        "volatility": 0.2,
        "dividend_yield": 0.0,
        "steps": 25
    });

    let response = client
        .post("http://localhost:3000/api/tree")
        .json(&request_body)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 400); // Bad request
}

#[tokio::test]
#[ignore]
async fn test_convergence_endpoint() {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "spot": 100.0,
        "strike": 100.0,
        "maturity": 1.0,
        "option_type": "Call",
        "style": "European",
        "rate": 0.05,
        "volatility": 0.2,
        "dividend_yield": 0.0,
        "step_values": [10, 20, 50, 100]
    });

    let response = client
        .post("http://localhost:3000/api/convergence")
        .json(&request_body)
        .send()
        .await
        .expect("Failed to send request");

    assert!(response.status().is_success());
    
    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    
    assert!(body["convergence_data"].is_array());
    let data = body["convergence_data"].as_array().unwrap();
    assert_eq!(data.len(), 4);
}

#[tokio::test]
#[ignore]
async fn test_scenarios_endpoint() {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "scenarios": [
            {
                "name": "Base Case",
                "spot": 100.0,
                "strike": 100.0,
                "maturity": 1.0,
                "option_type": "Call",
                "style": "European",
                "rate": 0.05,
                "volatility": 0.2,
                "dividend_yield": 0.0,
                "steps": 50
            },
            {
                "name": "High Vol",
                "spot": 100.0,
                "strike": 100.0,
                "maturity": 1.0,
                "option_type": "Call",
                "style": "European",
                "rate": 0.05,
                "volatility": 0.3,
                "dividend_yield": 0.0,
                "steps": 50
            }
        ]
    });

    let response = client
        .post("http://localhost:3000/api/scenarios")
        .json(&request_body)
        .send()
        .await
        .expect("Failed to send request");

    assert!(response.status().is_success());
    
    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    
    assert!(body["results"].is_array());
    let results = body["results"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    
    // High vol should have higher price
    let base_price = results[0]["price"].as_f64().unwrap();
    let high_vol_price = results[1]["price"].as_f64().unwrap();
    assert!(high_vol_price > base_price);
}

#[tokio::test]
#[ignore]
async fn test_params_endpoint() {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "spot": 100.0,
        "strike": 100.0,
        "maturity": 1.0,
        "rate": 0.05,
        "volatility": 0.2,
        "dividend_yield": 0.0,
        "steps": 50
    });

    let response = client
        .post("http://localhost:3000/api/params")
        .json(&request_body)
        .send()
        .await
        .expect("Failed to send request");

    assert!(response.status().is_success());
    
    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    
    assert!(body["params"].is_object());
    let params = &body["params"];
    
    // Check all CRR parameters are present
    assert!(params["dt"].is_number());
    assert!(params["u"].is_number());
    assert!(params["d"].is_number());
    assert!(params["p"].is_number());
    assert!(params["discount"].is_number());
    
    // Check u * d ≈ 1 (CRR property)
    let u = params["u"].as_f64().unwrap();
    let d = params["d"].as_f64().unwrap();
    assert!((u * d - 1.0).abs() < 0.0001);
}

#[tokio::test]
#[ignore]
async fn test_invalid_parameters() {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "spot": -100.0, // Invalid: negative spot
        "strike": 100.0,
        "maturity": 1.0,
        "option_type": "Call",
        "style": "European",
        "rate": 0.05,
        "volatility": 0.2,
        "dividend_yield": 0.0,
        "steps": 50
    });

    let response = client
        .post("http://localhost:3000/api/price")
        .json(&request_body)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 400); // Bad request
}

