use axum::{response::IntoResponse, Json};
use serde_json::json;

/// Simple health/root endpoint: GET /
pub async fn root() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "string-analyzer-api"
    }))
}
