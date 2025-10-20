use crate::models::{Item, Properties};
use axum::http::StatusCode;
use sqlx::{sqlite::SqliteRow, Sqlite, SqlitePool, QueryBuilder};
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Repo {
    pub pool: SqlitePool,
}

pub async fn init_pool(database_url: &str) -> SqlitePool {
    let pool = SqlitePool::connect(database_url).await.expect("connect db");
    // Looks for ./migrations at crate root (same level as Cargo.toml)
    sqlx::migrate!().run(&pool).await.expect("migrate");
    return pool;
}

pub async fn insert(repo: &Repo, item: &Item) -> Result<(), (StatusCode, String)> {
    let exists: Option<(i64,)> =
        sqlx::query_as("SELECT 1 FROM strings WHERE value = ? LIMIT 1")
            .bind(&item.value)
            .fetch_optional(&repo.pool)
            .await
            .map_err(internal_err)?;
    if exists.is_some() {
        return Err((StatusCode::CONFLICT, "String already exists".into()));
    }

    let freq_json = serde_json::to_string(&item.properties.character_frequency_map).unwrap();
    sqlx::query(
        r#"INSERT INTO strings (
            value, id, created_at, length, is_palindrome,
            unique_characters, word_count, sha256_hash, character_frequency_map
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(&item.value)
    .bind(&item.id)
    .bind(&item.created_at)
    .bind(item.properties.length as i64)
    .bind(if item.properties.is_palindrome { 1 } else { 0 })
    .bind(item.properties.unique_characters as i64)
    .bind(item.properties.word_count as i64)
    .bind(&item.properties.sha256_hash)
    .bind(freq_json)
    .execute(&repo.pool)
    .await
    .map_err(internal_err)?;
    Ok(())
}

pub async fn get(repo: &Repo, value: &str) -> Result<Item, (StatusCode, String)> {
    let row = sqlx::query(
        r#"SELECT value, id, created_at, length, is_palindrome,
                  unique_characters, word_count, sha256_hash, character_frequency_map
           FROM strings WHERE value = ?"#,
    )
    .bind(value)
    .fetch_optional(&repo.pool)
    .await
    .map_err(internal_err)?;

    match row {
        Some(r) => Ok(row_to_item(r)),
        None => Err((StatusCode::NOT_FOUND, "String not found".into())),
    }
}

pub async fn delete(repo: &Repo, value: &str) -> Result<(), (StatusCode, String)> {
    let affected = sqlx::query("DELETE FROM strings WHERE value = ?")
        .bind(value)
        .execute(&repo.pool)
        .await
        .map_err(internal_err)?
        .rows_affected();
    if affected == 0 {
        Err((StatusCode::NOT_FOUND, "String not found".into()))
    } else {
        Ok(())
    }
}

pub async fn list(
    repo: &Repo,
    is_palindrome: Option<bool>,
    min_length: Option<i64>,
    max_length: Option<i64>,
    word_count: Option<i64>,
    contains_character: Option<String>,
) -> Result<Vec<Item>, (StatusCode, String)> {
    let mut qb = QueryBuilder::<Sqlite>::new(
        "SELECT value, id, created_at, length, is_palindrome, unique_characters, word_count, sha256_hash, character_frequency_map FROM strings",
    );

    let mut first = true;
    let mut push_where = |qb: &mut QueryBuilder<Sqlite>| {
        if first {
            qb.push(" WHERE ");
            first = false;
        } else {
            qb.push(" AND ");
        }
    };

    if let Some(b) = is_palindrome {
        push_where(&mut qb);
        qb.push(" is_palindrome = ").push_bind(if b { 1_i64 } else { 0_i64 });
    }
    if let Some(min) = min_length {
        push_where(&mut qb);
        qb.push(" length >= ").push_bind(min);
    }
    if let Some(max) = max_length {
        push_where(&mut qb);
        qb.push(" length <= ").push_bind(max);
    }
    if let Some(wc) = word_count {
        push_where(&mut qb);
        qb.push(" word_count = ").push_bind(wc);
    }
    if let Some(ch) = contains_character {
        push_where(&mut qb);
        qb.push(" instr(value, ").push_bind(ch).push(") > 0");
    }

    let rows = qb
        .build()
        .fetch_all(&repo.pool)
        .await
        .map_err(internal_err)?;
    Ok(rows.into_iter().map(row_to_item).collect())
}

fn row_to_item(row: SqliteRow) -> Item {
    use sqlx::Row;
    let value: String = row.get("value");
    let id: String = row.get("id");
    let created_at: String = row.get("created_at");
    let length: i64 = row.get("length");
    let is_pal: i64 = row.get("is_palindrome");
    let unique_characters: i64 = row.get("unique_characters");
    let word_count: i64 = row.get("word_count");
    let sha256_hash: String = row.get("sha256_hash");
    let freq_json: String = row.get("character_frequency_map");
    let freq: BTreeMap<String, usize> = serde_json::from_str(&freq_json).unwrap_or_default();

    Item {
        id,
        value,
        properties: Properties {
            length: length as usize,
            is_palindrome: is_pal != 0,
            unique_characters: unique_characters as usize,
            word_count: word_count as usize,
            sha256_hash,
            character_frequency_map: freq,
        },
        created_at,
    }
}

fn internal_err<E: std::fmt::Display>(e: E) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, format!("internal error: {e}"))
}
