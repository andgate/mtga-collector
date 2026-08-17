use axum::{Json, Router, routing::get};
use serde::Serialize;

pub fn router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/state", get(current_state))
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    version: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "mtga-collector",
        version: env!("CARGO_PKG_VERSION"),
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CollectorState {
    tracking: bool,
    current_game: Option<serde_json::Value>,
}

async fn current_state() -> Json<CollectorState> {
    Json(CollectorState {
        tracking: false,
        current_game: None,
    })
}
