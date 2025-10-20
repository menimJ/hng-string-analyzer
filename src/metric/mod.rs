use axum::{routing::get, Router};
use axum_prometheus::PrometheusMetricLayer;

pub fn layer_and_router() -> (PrometheusMetricLayer<'static>, Router) {
    let (prom_layer, handle) = PrometheusMetricLayer::pair();

    let router = Router::new().route(
        "/metrics",
        get(|| async move { handle.render() }),
    );

    (prom_layer, router)
}
