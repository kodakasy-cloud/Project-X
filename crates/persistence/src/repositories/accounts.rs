use super::super::Database;

impl Database {
    pub async fn create_account(&self, username: &str, hash: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("INSERT INTO accounts (username, password_hash) VALUES ($1,$2) ON CONFLICT (username) DO NOTHING")
            .bind(username).bind(hash).execute(&self.0).await?;
        Ok(result.rows_affected() == 1)
    }
    pub async fn credentials(&self, username: &str) -> Result<Option<(i64, String)>, sqlx::Error> {
        sqlx::query_as("SELECT id, password_hash FROM accounts WHERE username = $1")
            .bind(username)
            .fetch_optional(&self.0)
            .await
    }
}
