use super::Database;
use super::error::startup_error;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

impl Database {
    pub async fn connect(url: &str) -> Result<Self, std::io::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(8)
            .acquire_timeout(Duration::from_secs(5))
            .connect(url)
            .await
            .map_err(|error| startup_error("conexão", &error))?;
        sqlx::migrate!("../../migrations")
            .run(&pool)
            .await
            .map_err(|error| {
                // SQLx migration errors can contain SQL text. Do not print raw errors.
                let error: sqlx::Error = error.into();
                startup_error("migração", &error)
            })?;
        Ok(Self(pool))
    }

    pub async fn healthy(&self) -> bool {
        sqlx::query("SELECT 1").execute(&self.0).await.is_ok()
    }
}
