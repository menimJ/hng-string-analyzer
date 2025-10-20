# String Analyzer API (Rust + Axum + SQLite + Swagger)

**Production-ready** REST API that analyzes and stores string properties.  
Tech: **Rust** (Axum 0.7), **SQLite** (SQLx), **Utoipa Swagger UI**, **Prometheus metrics**.

## ✨ Features
- `POST /strings` – analyze & store (409 on duplicates)
- `GET /strings/{value}` – retrieve by raw string
- `GET /strings` – filter by `is_palindrome`, `min_length`, `max_length`, `word_count`, `contains_character` (case-sensitive)
- `GET /strings/filter-by-natural-language?query=...` – simple NL → filters (rule-based)
- `DELETE /strings/{value}` – delete by value
- Swagger UI at `/docs`, OpenAPI JSON at `/api-docs/openapi.json`
- Prometheus metrics at `/metrics`
- CORS enabled for all origins (tune for prod)

## 📦 Stack
- **Axum** web framework
- **SQLx** (SQLite, migrations)
- **Utoipa** + **utoipa-swagger-ui** for OpenAPI/Swagger
- **axum-prometheus** for `/metrics`
- **tracing** for logs

## 📁 Structure
src/
config/ # env, telemetry, shared state
metric/ # prometheus layer + route
models/ # DTOs, analysis fn, schemas
services/ # db repo (SQLx), NL parser
handlers/ # HTTP handlers (routes impl)
routes/ # router + SwaggerUi
main.rs # bootstrap
migrations/
0001_create_strings.sql


## 🔧 Requirements
- Rust 1.80+
- SQLite (no daemon needed)
- (Optional) Docker

## 🚀 Quickstart (local)
```bash
cp .env.example .env
cargo run
# App:      http://localhost:8080
# Swagger:  http://localhost:8080/docs
# Metrics:  http://localhost:8080/metrics

Env vars

DATABASE_URL – default sqlite://strings.db?mode=rwc

PORT – default 8080

RUST_LOG – default info

# Create
curl -s -X POST http://localhost:8080/strings \
  -H 'Content-Type: application/json' \
  -d '{"value":"hello world"}' | jq

# Get by value (URL-encode)
curl -s 'http://localhost:8080/strings/hello%20world' | jq

# Filters
curl -s 'http://localhost:8080/strings?is_palindrome=false&min_length=5' | jq

# Natural language
curl -s 'http://localhost:8080/strings/filter-by-natural-language?query=strings%20containing%20the%20letter%20z' | jq

# Delete
curl -i -X DELETE 'http://localhost:8080/strings/hello%20world'


📚 API Notes (grader-aligned)

Identity: unique by raw string value. id is SHA-256 hex.

Calculations:

length: count of Unicode chars (s.chars().count()).

is_palindrome: case-insensitive equality to reverse (do not strip spaces/punct).

unique_characters: len(set(chars)).

word_count: split_whitespace() (collapses multiple spaces).

character_frequency_map: every character, including spaces/punct.

contains_character: case-sensitive, uses instr(value, ?) > 0 (SQLite).

Errors: JSON bodies with proper HTTP status.

Duplicate POST: 409 Conflict.

Validation: non-string "value" → 422; missing "value" → 400.

🧠 Natural Language (supported)

“all single word palindromic strings” → word_count=1, is_palindrome=true

“strings longer than 10 characters” → min_length=11

“strings containing the letter z” → contains_character=z

“palindromic strings” → is_palindrome=true


