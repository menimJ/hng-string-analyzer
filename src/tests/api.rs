use std::path::PathBuf;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Extension, Router,
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt; // for `oneshot`

use string_analyzer_api::{
    config::state::AppState,
    routes,
    services::db::init_pool,
};

/// Build an app instance backed by a fresh temp SQLite database.
async fn build_app() -> Router {
    // temp file DB per test
    let dir = tempfile::tempdir().expect("temp dir");
    let db_path: PathBuf = dir.path().join("it.db");
    let url = format!("sqlite://{}?mode=rwc", db_path.to_string_lossy());

    let pool = init_pool(&url).await;
    let state = AppState { pool };

    // Only the API routes are needed here; inject state via Extension
    routes::api_router()
        .layer(Extension(state))
}

/// Helper to read JSON body
async fn read_json(res: axum::response::Response) -> (StatusCode, Value) {
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }));
    (status, v)
}

#[tokio::test]
async fn root_endpoint_ok() {
    let app = build_app().await;

    let res = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    let (status, body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["service"], "string-analyzer-api");
}

#[tokio::test]
async fn create_get_list_nl_delete_flow() {
    let app = build_app().await;

    // 1) Create "hello world"
    let req_body = json!({ "value": "hello world" }).to_string();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/strings")
                .header("content-type", "application/json")
                .body(Body::from(req_body))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = read_json(res).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["value"], "hello world");
    assert_eq!(body["properties"]["length"], 11);
    assert_eq!(body["properties"]["is_palindrome"], false);
    assert_eq!(body["properties"]["word_count"], 2);

    // 2) Duplicate should 409
    let req_body = json!({ "value": "hello world" }).to_string();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/strings")
                .header("content-type", "application/json")
                .body(Body::from(req_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);

    // 3) GET /strings/{value}
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/strings/hello%20world")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["value"], "hello world");

    // 4) Create a palindrome "level"
    let req_body = json!({ "value": "level" }).to_string();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/strings")
                .header("content-type", "application/json")
                .body(Body::from(req_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);

    // 5) GET /strings?is_palindrome=true (should include "level")
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/strings?is_palindrome=true")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["count"].as_u64().unwrap_or(0) >= 1);
    let data = body["data"].as_array().unwrap();
    assert!(data.iter().any(|item| item["value"] == "level"));

    // 6) Natural language filter: palindromic strings
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/strings/filter-by-natural-language?query=palindromic%20strings")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["interpreted_query"]["parsed_filters"]["is_palindrome"], true);
    let data = body["data"].as_array().unwrap();
    assert!(data.iter().any(|item| item["value"] == "level"));

    // 7) Delete "hello world" and confirm 404 afterwards
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/strings/hello%20world")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/strings/hello%20world")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}
