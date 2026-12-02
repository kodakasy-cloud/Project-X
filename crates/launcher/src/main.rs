mod database;
mod diagnostics;
mod report;
mod startup;

use report::Report;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("[ERRO] {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    println!(
        "\n================================================\n       P R O J E T O   X  |  NATIVE LAUNCHER\n       V{}  /  LOCAL DEVELOPMENT\n================================================\n",
        env!("CARGO_PKG_VERSION")
    );
    let mut report = Report::default();
    report.add("Estrutura", diagnostics::structure());
    let prepared = std::env::args().any(|arg| arg == "--prepared");
    if !prepared {
        report.add("Rust", diagnostics::command("rustc", &["--version"]));
        report.add("Cargo", diagnostics::command("cargo", &["--version"]));
    }
    if cfg!(windows) {
        report.add("Servico PostgreSQL", diagnostics::postgres_service());
    }
    report.add("Porta PostgreSQL", diagnostics::database_port());
    report.add("Porta do jogo", diagnostics::game_port());
    if report.ready() && !prepared {
        report.add(
            "Build servidor",
            diagnostics::command(
                "cargo",
                &["build", "-p", "project-x-server", "--target-dir", "target"],
            ),
        );
    }
    report.add(
        "Executavel",
        if startup::executable().is_file() {
            Ok("Encontrado".into())
        } else {
            Err("Executavel ausente".into())
        },
    );
    if !report.ready() {
        report.save().map_err(|e| e.to_string())?;
        return Err("Verificacoes falharam; autenticacao e inicio nao executados".into());
    }
    let password =
        rpassword::prompt_password("Senha PostgreSQL de project_x: ").map_err(|e| e.to_string())?;
    report.add(
        "Autenticacao SQL",
        if password.is_empty() {
            Err("Senha vazia".into())
        } else {
            database::verify(&password).await
        },
    );
    report.save().map_err(|e| e.to_string())?;
    if !report.ready() {
        return Err("Banco nao aprovado".into());
    }
    if std::env::args().any(|arg| arg == "--setup-admin") {
        let url = database::connection_url(&password);
        drop(password);
        let status = std::process::Command::new(startup::executable())
            .arg("--setup-admin")
            .env("DATABASE_URL", url)
            .env_remove("PGPASSWORD")
            .status()
            .map_err(|e| e.to_string())?;
        return if status.success() {
            Ok(())
        } else {
            Err("Configuracao ADM falhou".into())
        };
    }
    if !startup::confirm().map_err(|e| e.to_string())? {
        println!("Inicializacao cancelada.");
        return Ok(());
    }
    let url = database::connection_url(&password);
    drop(password);
    startup::launch(&url)
}
