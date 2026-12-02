use super::super::Database;

impl Database {
    pub async fn create_session(&self, account: i64, hash: &[u8]) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO sessions (account_id, token_hash) VALUES ($1,$2)")
            .bind(account)
            .bind(hash)
            .execute(&self.0)
            .await?;
        Ok(())
    }
    pub async fn session_user(&self, hash: &[u8]) -> Result<Option<String>, sqlx::Error> {
        sqlx::query_scalar("SELECT a.username FROM sessions s JOIN accounts a ON a.id = s.account_id WHERE s.token_hash = $1 AND s.expires_at > now()")
            .bind(hash).fetch_optional(&self.0).await
    }
    pub async fn revoke_session(&self, hash: &[u8]) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(hash)
            .execute(&self.0)
            .await?;
        Ok(())
    }
    pub async fn clean_sessions(&self) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM sessions WHERE expires_at <= now()")
            .execute(&self.0)
            .await?;
        Ok(())
    }
}
