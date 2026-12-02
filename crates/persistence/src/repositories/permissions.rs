use super::super::Database;

impl Database {
    /// Local operator only. The HTTP registration path never sets this role.
    pub async fn provision_admin(&self, username: &str, hash: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.0.begin().await?;
        let id: i64 = sqlx::query_scalar("INSERT INTO accounts (username, password_hash, role) VALUES ($1, $2, 'admin') ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = 'admin' RETURNING id")
            .bind(username).bind(hash).fetch_one(&mut *tx).await?;
        sqlx::query("DELETE FROM sessions WHERE account_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }
    pub async fn session_profile(
        &self,
        hash: &[u8],
    ) -> Result<Option<(String, String)>, sqlx::Error> {
        sqlx::query_as("SELECT a.username, a.role FROM sessions s JOIN accounts a ON a.id = s.account_id WHERE s.token_hash = $1 AND s.expires_at > now()")
            .bind(hash).fetch_optional(&self.0).await
    }
}
