pub(super) fn startup_error(stage: &str, error: &sqlx::Error) -> std::io::Error {
    let detail = match error {
        sqlx::Error::Database(db) => {
            let code = db.code();
            match code.as_deref() {
                Some("28P01") => "senha incorreta ou usuário inválido (28P01)",
                Some("28000") => "autorização inválida (28000)",
                Some("3D000") => "banco inexistente (3D000)",
                Some("42501") => "permissão insuficiente (42501)",
                _ => "erro reportado pelo PostgreSQL",
            }
            .to_owned()
        }
        sqlx::Error::PoolTimedOut => "tempo limite do pool excedido".to_owned(),
        sqlx::Error::Io(error) => format!("falha de rede ({:?})", error.kind()),
        sqlx::Error::Configuration(_) => "configuração de conexão inválida".to_owned(),
        _ => "verifique configuração, permissões e histórico de migrações".to_owned(),
    };
    std::io::Error::other(format!("PostgreSQL: falha na etapa de {stage}: {detail}"))
}
