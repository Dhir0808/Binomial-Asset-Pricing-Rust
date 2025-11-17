use gloo_net::http::Request;
use super::types::*;

const API_BASE_URL: &str = "http://localhost:3000/api";

pub async fn price_option(req: PricingRequest) -> Result<PricingResponse, String> {
    let response = Request::post(&format!("{}/price", API_BASE_URL))
        .json(&req)
        .map_err(|e| format!("Failed to serialize request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Failed to send request: {}", e))?;

    if response.ok() {
        response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        Err(format!("Server error: {}", response.status()))
    }
}

pub async fn get_tree(req: TreeRequest) -> Result<TreeResponse, String> {
    let response = Request::post(&format!("{}/tree", API_BASE_URL))
        .json(&req)
        .map_err(|e| format!("Failed to serialize request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Failed to send request: {}", e))?;

    if response.ok() {
        response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        Err(format!("Server error: {}", response.status()))
    }
}

pub async fn get_convergence(req: ConvergenceRequest) -> Result<ConvergenceResponse, String> {
    let response = Request::post(&format!("{}/convergence", API_BASE_URL))
        .json(&req)
        .map_err(|e| format!("Failed to serialize request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Failed to send request: {}", e))?;

    if response.ok() {
        response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        Err(format!("Server error: {}", response.status()))
    }
}

pub async fn compare_scenarios(req: ScenarioRequest) -> Result<ScenarioResponse, String> {
    let response = Request::post(&format!("{}/scenarios", API_BASE_URL))
        .json(&req)
        .map_err(|e| format!("Failed to serialize request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Failed to send request: {}", e))?;

    if response.ok() {
        response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        Err(format!("Server error: {}", response.status()))
    }
}

pub async fn get_params(req: ParamsRequest) -> Result<ParamsResponse, String> {
    let response = Request::post(&format!("{}/params", API_BASE_URL))
        .json(&req)
        .map_err(|e| format!("Failed to serialize request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Failed to send request: {}", e))?;

    if response.ok() {
        response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        Err(format!("Server error: {}", response.status()))
    }
}

