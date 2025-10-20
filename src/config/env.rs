use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub port: u16,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://strings.db?mode=rwc".into());
        let port = env::var("PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(8080);
        Self { database_url, port }
    }
}
