use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct CreateRequest {
    pub value: serde_json::Value, // lets us return 422 for non-string types
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct Properties {
    pub length: usize,
    pub is_palindrome: bool,
    pub unique_characters: usize,
    pub word_count: usize,
    pub sha256_hash: String,
    pub character_frequency_map: BTreeMap<String, usize>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct Item {
    pub id: String,
    pub value: String,
    pub properties: Properties,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone, Default)]
pub struct FiltersApplied {
    pub is_palindrome: Option<bool>,
    pub min_length: Option<i64>,
    pub max_length: Option<i64>,
    pub word_count: Option<i64>,
    pub contains_character: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct ListResponse {
    pub data: Vec<Item>,
    pub count: usize,
    pub filters_applied: Option<FiltersApplied>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct InterpretedQuery {
    pub original: String,
    pub parsed_filters: FiltersApplied,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct NaturalLanguageResponse {
    pub data: Vec<Item>,
    pub count: usize,
    pub interpreted_query: InterpretedQuery,
}

pub fn analyze(value: &str) -> Item {
    let lower = value.to_lowercase();
    let is_palindrome = lower.chars().eq(lower.chars().rev());
    let length = value.chars().count();
    let unique_characters = value.chars().collect::<HashSet<_>>().len();
    let word_count = value.split_whitespace().count();

    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    let sha256_hash = format!("{:x}", hasher.finalize());

    let mut character_frequency_map = BTreeMap::new();
    for ch in value.chars() {
        *character_frequency_map.entry(ch.to_string()).or_insert(0) += 1;
    }

    let created_at = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);

    Item {
        id: sha256_hash.clone(),
        value: value.to_string(),
        properties: Properties {
            length,
            is_palindrome,
            unique_characters,
            word_count,
            sha256_hash,
            character_frequency_map,
        },
        created_at,
    }
}
