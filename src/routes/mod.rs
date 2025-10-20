use axum::{
    routing::{get, post},
    response::Html,
    Json, Router,
};
use utoipa::OpenApi;

use crate::handlers::{health, strings as h}; // use crate::handlers::strings as h;
use crate::models::*;

/// OpenAPI document covering all string endpoints & schemas
#[derive(OpenApi)]
#[openapi(
    paths(
        h::create_string,
        h::get_string,
        h::list_strings,
        h::nl_filter_strings,
        h::delete_string
    ),
    components(schemas(
        CreateRequest,
        ErrorResponse,
        Properties,
        Item,
        ListResponse,
        FiltersApplied,
        InterpretedQuery,
        NaturalLanguageResponse,
        h::ListQuery,
        h::NlQuery
    )),
    tags((name = "strings", description = "String analysis API"))
)]
pub struct ApiDoc;

/// Core API routes (stateless)
pub fn api_router() -> Router {
    Router::new()
        .route("/", get(health::root))  // <-- default endpoint
        .route("/strings", post(h::create_string).get(h::list_strings))
        .route(
            "/strings/filter-by-natural-language",
            get(h::nl_filter_strings),
        )
        .route(
            "/strings/*string_value",
            get(h::get_string).delete(h::delete_string),
        )
}

/// Docs router: serves OpenAPI JSON and a Swagger UI page via CDN.
pub fn docs_router() -> Router {
    Router::new()
        .route("/api-docs/openapi.json", get(openapi_json))
        .route("/docs", get(swagger_ui))
}

async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

async fn swagger_ui() -> Html<String> {
    // Simple Swagger UI (CDN) page pointing at our OpenAPI JSON
    Html(format!(
        r#"<!DOCTYPE html>
<html>
  <head>
    <meta charset="utf-8"/>
    <title>API Docs</title>
    <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css"/>
  </head>
  <body>
    <div id="swagger-ui"></div>
    <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
    <script>
      window.onload = () => {{
        window.ui = SwaggerUIBundle({{
          url: '/api-docs/openapi.json',
          dom_id: '#swagger-ui'
        }});
      }};
    </script>
  </body>
</html>"#
    ))
}
