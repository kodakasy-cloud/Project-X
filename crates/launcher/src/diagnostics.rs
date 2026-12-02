use std::{
    net::{TcpListener, TcpStream},
    path::Path,
    process::Command,
    time::Duration,
};

pub fn command(program: &str, args: &[&str]) -> Result<String, String> {
    let status = Command::new(program)
        .args(args)
        .env_remove("DATABASE_URL")
        .env_remove("PGPASSWORD")
        .status()
        .map_err(|e| format!("Falha ao executar {program}: {e}"))?;
    if status.success() {
        Ok("Aprovado".into())
    } else {
        Err(format!(
            "{program} retornou {status}; consulte a saida acima"
        ))
    }
}

pub fn structure() -> Result<String, String> {
    for file in [
        "Cargo.toml",
        "rust-toolchain.toml",
        "client/index.html",
        "client/styles/main.css",
        "client/styles/graphics.css",
        "client/src/core/dom.js",
        "client/src/ui/world-status.js",
        "client/src/auth/accounts.js",
        "client/src/network/websocket.js",
        "client/src/ui/simulation-status.js",
        "client/src/network/movement-channel.js",
        "client/src/game/terrain.js",
        "client/src/game/collision.js",
        "client/src/game/graphics.js",
        "server/Cargo.toml",
        "server/src/http/assets.rs",
        "migrations/0001_world_metadata.sql",
        "migrations/0002_accounts.sql",
        "migrations/0003_character_positions.sql",
        "migrations/0004_account_roles.sql",
        "crates/launcher/Cargo.toml",
        "crates/game-core/Cargo.toml",
        "crates/protocol/Cargo.toml",
        "crates/client-core/Cargo.toml",
        "crates/security/Cargo.toml",
        "crates/persistence/Cargo.toml",
    ] {
        if !Path::new(file).is_file() {
            return Err(format!("Arquivo ausente: {file}"));
        }
    }
    Ok("Arquivos essenciais presentes".into())
}

pub fn database_port() -> Result<String, String> {
    TcpStream::connect_timeout(&([127, 0, 0, 1], 5432).into(), Duration::from_secs(3))
        .map(|_| "127.0.0.1:5432 acessivel".into())
        .map_err(|e| format!("PostgreSQL inacessivel: {e}"))
}

pub fn game_port() -> Result<String, String> {
    TcpListener::bind("127.0.0.1:3100")
        .map(|_| "127.0.0.1:3100 livre".into())
        .map_err(|e| format!("Porta 3100 indisponivel: {e}"))
}

/// sc query can succeed even if the service is stopped. Check the state too.
pub fn postgres_service() -> Result<String, String> {
    let output = Command::new("sc.exe")
        .args(["query", "postgresql-x64-19"])
        .output()
        .map_err(|e| format!("Falha ao consultar servico: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if output.status.success()
        && stdout.lines().any(|line| {
            line.split_once(':').is_some_and(|(_, value)| {
                let mut words = value.split_whitespace();
                words.next() == Some("4") && words.next().is_some()
            })
        })
    {
        Ok("postgresql-x64-19 em execucao".into())
    } else {
        Err("Servico postgresql-x64-19 ausente ou parado".into())
    }
}
