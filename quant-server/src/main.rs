mod api;

use axum::{
    routing::{get, post},
    Router,
    http::{Method, StatusCode},
    response::IntoResponse,
};
use tower_http::cors::{CorsLayer, Any};
use std::net::SocketAddr;

use api::routes::*;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Build CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(Any);

    // Build router
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .route("/api/price", post(price_option_handler))
        .route("/api/tree", post(tree_handler))
        .route("/api/convergence", post(convergence_handler))
        .route("/api/scenarios", post(scenarios_handler))
        .route("/api/params", post(params_handler))
        .layer(cors);

    // Run server
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("🚀 Quant Server listening on http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> impl IntoResponse {
    (
        StatusCode::OK,
        "Quant Server API - Binomial Option Pricing\n\
        \nEndpoints:\n\
        POST /api/price - Price an option\n\
        POST /api/tree - Get tree structure\n\
        POST /api/convergence - Get convergence data\n\
        POST /api/scenarios - Compare scenarios\n\
        POST /api/params - Get binomial parameters\n\
        GET /health - Health check\n"
    )
}

async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}
