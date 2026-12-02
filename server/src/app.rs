use crate::{admin, config, http, simulation};
use project_x_persistence::Database;
use std::{env, error::Error};

pub async fn run() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();
    if env::args().any(|arg| arg == "--setup-admin") {
        return admin::setup().await;
    }
    let address = config::address()?;
    let listener = tokio::net::TcpListener::bind(address).await?;
    let database = match env::var("DATABASE_URL") {
        Ok(url) => Some(Database::connect(&url).await?),
        Err(env::VarError::NotPresent) => {
            tracing::warn!("Modo local sem persistência; DATABASE_URL não definida");
            None
        }
        Err(error) => return Err(error.into()),
    };
    if let Some(db) = database.clone() {
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(3600));
            loop {
                interval.tick().await;
                if db.clean_sessions().await.is_err() {
                    tracing::warn!("Falha na limpeza de sessões");
                }
            }
        });
    }
    tracing::info!(address = %listener.local_addr()?, database = database.is_some(), "Projeto X iniciado");
    let (feed, simulation_task) = simulation::start();
    tracing::info!(
        target_tps = project_x_game_core::simulation::TICKS_PER_SECOND,
        "Simulacao iniciada"
    );
    let periodic = database.clone().map(|db| {
        let feed = feed.clone();
        tokio::spawn(async move {
            let mut timer = tokio::time::interval(std::time::Duration::from_secs(10));
            timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                timer.tick().await;
                if feed.flush(&db).await.is_err() {
                    tracing::warn!(
                        "Falha no salvamento periodico; nova tentativa no proximo ciclo"
                    );
                }
            }
        })
    });
    let shutdown_feed = feed.clone();
    let result = axum::serve(listener, http::router(database.clone(), feed.clone()))
        .with_graceful_shutdown(async move {
            if let Err(error) = tokio::signal::ctrl_c().await {
                tracing::error!(%error, "Falha no sinal de encerramento");
            }
            shutdown_feed.stop();
        })
        .await;
    feed.stop();
    if let Some(task) = periodic {
        task.abort();
        let _ = task.await;
    }
    let saved = if let Some(db) = database {
        let result = feed.flush(&db).await;
        if result.is_ok() {
            tracing::info!("Posicoes salvas no encerramento");
        }
        result
    } else {
        Ok(())
    };
    simulation_task.abort();
    let _ = simulation_task.await;
    saved?;
    result?;
    Ok(())
}
