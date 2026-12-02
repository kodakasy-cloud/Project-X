//! PostgreSQL facade. SQL belongs in domain repositories.
mod database;
mod error;
mod repositories;

#[derive(Clone)]
pub struct Database(sqlx::PgPool);
