mod config;
mod metric;
mod models;
mod services;
mod handlers;
mod routes;

use std::net::SocketAddr;
use axum::Extension;
use config::{env::AppConfig, telemetry::init_tracing, state::AppState};
use dotenvy::dotenv;
use services::db::init_pool;
use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() {
    dotenv().ok();
    init_tracing();
    let cfg = AppConfig::from_env();

    let pool = init_pool(&cfg.database_url).await;
    let state = AppState { pool };

    // Prometheus layer + /metrics (stateless)
    let (metrics_layer, metrics_router) = metric::layer_and_router();

    // Build app as stateless Router<()>; inject AppState via Extension
    let app = routes::api_router()
        .merge(routes::docs_router())   // <— serve OpenAPI JSON + Swagger UI CDN
        .merge(metrics_router)
        .layer(metrics_layer)
        .layer(Extension(state))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods(Any),
        );

    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.port));
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
