use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use sqlx::{Connection, PgConnection, postgres::PgConnectOptions};
use std::time::Duration;

fn safe_error(error: sqlx::Error) -> String {
    match error {
        sqlx::Error::Database(db) => format!(
            "PostgreSQL SQLSTATE {}",
            db.code().as_deref().unwrap_or("desconhecido")
        ),
        sqlx::Error::Io(e) => format!("Falha de rede: {:?}", e.kind()),
        _ => "Falha SQLx; confira conexao e permissoes".into(),
    }
}

pub async fn verify(password: &str) -> Result<String, String> {
    let options = PgConnectOptions::new()
        .host("127.0.0.1")
        .port(5432)
        .username("project_x")
        .database("project_x")
        .password(password);
    tokio::time::timeout(Duration::from_secs(10), async {
        let mut conn = PgConnection::connect_with(&options).await.map_err(safe_error)?;
        let allowed: bool = sqlx::query_scalar("SELECT current_user = 'project_x' AND current_database() = 'project_x' AND has_schema_privilege(current_user, 'public', 'USAGE') AND has_schema_privilege(current_user, 'public', 'CREATE') AND NOT (SELECT rolsuper FROM pg_roles WHERE rolname = current_user)")
            .fetch_one(&mut conn).await.map_err(safe_error)?;
        if !allowed { return Err("Usuario, banco ou privilegios inadequados".into()); }
        Ok("Autenticacao SQL e permissoes de schema aprovadas".into())
    }).await.map_err(|_| "Tempo limite SQL excedido".to_owned())?
}

pub fn connection_url(password: &str) -> String {
    format!(
        "postgres://project_x:{}@127.0.0.1:5432/project_x",
        utf8_percent_encode(password, NON_ALPHANUMERIC)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encodes_reserved_characters() {
        assert_eq!(
            connection_url("a@b:c%"),
            "postgres://project_x:a%40b%3Ac%25@127.0.0.1:5432/project_x"
        );
    }
}
