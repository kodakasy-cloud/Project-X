use super::super::Database;

impl Database {
    pub async fn load_position(&self, username: &str) -> Result<Option<(f32, f32)>, sqlx::Error> {
        sqlx::query_as("SELECT p.x, p.y FROM character_positions p JOIN accounts a ON a.id = p.account_id WHERE a.username = $1")
            .bind(username).fetch_optional(&self.0).await
    }

    pub async fn save_positions(
        &self,
        positions: &[(String, (f32, f32))],
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.0.begin().await?;
        for (username, (x, y)) in positions {
            sqlx::query("INSERT INTO character_positions (account_id, x, y) SELECT id, $2, $3 FROM accounts WHERE username = $1 ON CONFLICT (account_id) DO UPDATE SET x = EXCLUDED.x, y = EXCLUDED.y, updated_at = now()")
                .bind(username).bind(x).bind(y).execute(&mut *tx).await?;
        }
        tx.commit().await
    }
}
