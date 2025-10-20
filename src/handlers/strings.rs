use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::IntoResponse,
    Json, Extension, // <-- add Extension
};
use serde::Deserialize;
use utoipa::{ToSchema, IntoParams};

use crate::config::state::AppState;
use crate::models::*;
use crate::services::{db, db::Repo, nl::parse_nl};

#[derive(Deserialize, ToSchema, IntoParams)]
pub struct ListQuery {
    pub is_palindrome: Option<bool>,
    pub min_length: Option<i64>,
    pub max_length: Option<i64>,
    pub word_count: Option<i64>,
    pub contains_character: Option<String>,
}

#[derive(Deserialize, ToSchema, IntoParams)]
pub struct NlQuery { pub query: String }

#[utoipa::path(
    post,
    path = "/strings",
    request_body = CreateRequest,
    responses((status = 201, body = Item), (status = 400, body = ErrorResponse), (status = 409, body = ErrorResponse)),
    tag = "strings"
)]
pub async fn create_string(
    Extension(state): Extension<AppState>,           // <-- here
    Json(payload): Json<CreateRequest>,
) -> impl IntoResponse {
    let value = match payload.value {
        serde_json::Value::String(s) => s,
        serde_json::Value::Null => return (StatusCode::BAD_REQUEST, Json(ErrorResponse{ error: "missing 'value'".into()})).into_response(),
        _ => return (StatusCode::UNPROCESSABLE_ENTITY, Json(ErrorResponse{ error: "'value' must be string".into()})).into_response(),
    };

    let item = crate::models::analyze(&value);
    let repo = Repo { pool: state.pool.clone() };
    match db::insert(&repo, &item).await {
        Ok(()) => (StatusCode::CREATED, Json(item)).into_response(),
        Err((code, msg)) => (code, Json(ErrorResponse{ error: msg })).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/strings/{string_value}",
    params(("string_value" = String, Path, description = "Raw string value (URL-encoded)")),
    responses((status = 200, body = Item), (status = 404, body = ErrorResponse)),
    tag = "strings"
)]
pub async fn get_string(
    Extension(state): Extension<AppState>,            // <-- here
    Path(string_value): Path<String>,
) -> impl IntoResponse {
    let repo = Repo { pool: state.pool.clone() };
    match db::get(&repo, &string_value).await {
        Ok(item) => (StatusCode::OK, Json(item)).into_response(),
        Err((code, msg)) => (code, Json(ErrorResponse{ error: msg })).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/strings",
    params(ListQuery),
    responses((status = 200, body = ListResponse), (status = 400, body = ErrorResponse)),
    tag = "strings"
)]
pub async fn list_strings(
    Extension(state): Extension<AppState>,            // <-- here
    Query(q): Query<ListQuery>,
) -> impl IntoResponse {
    if let Some(ref s) = q.contains_character {
        if s.chars().count() != 1 {
            return (StatusCode::BAD_REQUEST, Json(ErrorResponse{ error: "contains_character must be a single character".into()})).into_response();
        }
    }
    let repo = Repo { pool: state.pool.clone() };
    match db::list(&repo, q.is_palindrome, q.min_length, q.max_length, q.word_count, q.contains_character.clone()).await {
        Ok(items) => {
            let resp = ListResponse {
                count: items.len(),
                data: items,
                filters_applied: Some(FiltersApplied {
                    is_palindrome: q.is_palindrome,
                    min_length: q.min_length,
                    max_length: q.max_length,
                    word_count: q.word_count,
                    contains_character: q.contains_character,
                })
            };
            (StatusCode::OK, Json(resp)).into_response()
        }
        Err((code, msg)) => (code, Json(ErrorResponse{ error: msg })).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/strings/filter-by-natural-language",
    params(NlQuery),
    responses((status = 200, body = NaturalLanguageResponse), (status = 400, body = ErrorResponse), (status = 422, body = ErrorResponse)),
    tag = "strings"
)]
pub async fn nl_filter_strings(
    Extension(state): Extension<AppState>,           // <-- here
    Query(q): Query<NlQuery>,
) -> impl IntoResponse {
    let parsed = match parse_nl(&q.query) {
        Ok(f) => f,
        Err(e) if e.contains("Unable") => return (StatusCode::BAD_REQUEST, Json(ErrorResponse{ error: e })).into_response(),
        Err(e) => return (StatusCode::UNPROCESSABLE_ENTITY, Json(ErrorResponse{ error: e })).into_response(),
    };

    let repo = Repo { pool: state.pool.clone() };
    let items = match db::list(&repo, parsed.is_palindrome, parsed.min_length, parsed.max_length, parsed.word_count, parsed.contains_character.clone()).await {
        Ok(v) => v,
        Err((code, msg)) => return (code, Json(ErrorResponse{ error: msg })).into_response(),
    };

    let response = NaturalLanguageResponse {
        count: items.len(),
        data: items,
        interpreted_query: InterpretedQuery { original: q.query.clone(), parsed_filters: parsed },
    };
    (StatusCode::OK, Json(response)).into_response()
}

#[utoipa::path(
    delete,
    path = "/strings/{string_value}",
    params(("string_value" = String, Path)),
    responses((status = 204), (status = 404, body = ErrorResponse)),
    tag = "strings"
)]
pub async fn delete_string(
    Extension(state): Extension<AppState>,            // <-- here
    Path(string_value): Path<String>,
) -> impl IntoResponse {
    let repo = Repo { pool: state.pool.clone() };
    match db::delete(&repo, &string_value).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err((code, msg)) => (code, Json(ErrorResponse{ error: msg })).into_response(),
    }
}
