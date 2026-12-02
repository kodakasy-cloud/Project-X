use axum::extract::ws::{Message, WebSocket};
use project_x_persistence::Database;
use project_x_protocol::{ClientMessage, NETWORK_VERSION, ServerMessage};
use std::time::Duration;
use tokio::time::{Instant, timeout};

async fn authorized(db: &Database, hash: &[u8; 32]) -> bool {
    matches!(
        timeout(Duration::from_secs(3), db.session_user(hash)).await,
        Ok(Ok(Some(_)))
    )
}

async fn send(socket: &mut WebSocket, message: ServerMessage) -> bool {
    let Ok(text) = serde_json::to_string(&message) else {
        return false;
    };
    matches!(
        timeout(
            Duration::from_secs(3),
            socket.send(Message::Text(text.into()))
        )
        .await,
        Ok(Ok(()))
    )
}

pub(super) async fn connection(
    mut socket: WebSocket,
    db: Database,
    hash: [u8; 32],
    player: crate::simulation::Player,
) {
    tracing::info!("Jogador conectado ao mundo");
    if !send(
        &mut socket,
        ServerMessage::Welcome {
            protocol: NETWORK_VERSION,
        },
    )
    .await
    {
        return;
    }
    let mut verify = tokio::time::interval(Duration::from_secs(15));
    let mut frames = tokio::time::interval(Duration::from_millis(100));
    frames.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut window = Instant::now();
    let mut count = 0u32;
    let mut last = Instant::now();
    let mut previous_input = (0.0, 0.0);
    loop {
        tokio::select! {
            _ = verify.tick() => {
                if last.elapsed() >= Duration::from_secs(45) || !authorized(&db, &hash).await { break; }
            }
            _ = frames.tick() => {
                let Some(frame)=player.snapshot() else {break;};
                if !send(&mut socket,frame).await {break;}
            }
            incoming = socket.recv() => {
                let Some(Ok(message)) = incoming else { break; };
                if window.elapsed() >= Duration::from_secs(1) { window = Instant::now(); count = 0; }
                count += 1;
                if count > 20 { tracing::warn!("WebSocket: limite de mensagens excedido"); break; }
                match message {
                    Message::Text(text) => {
                        let Ok(message) = serde_json::from_str::<ClientMessage>(&text) else { tracing::warn!("WebSocket: mensagem invalida"); break; };
                        last = Instant::now();
                        match message {
                            ClientMessage::Ping { nonce } => { if !send(&mut socket, ServerMessage::Pong {nonce}).await {break;} },
                            ClientMessage::Move { dx, dy } => {
                                if !dx.is_finite() || !dy.is_finite() || dx.abs() > 1.0 || dy.abs() > 1.0 {
                                    break;
                                }

                                if previous_input != (dx, dy) {
                                    tracing::debug!(dx, dy, "Entrada de movimento");
                                    previous_input = (dx, dy);
                                }

                                player.input(dx, dy);
                            }
                        }
                    }
                    Message::Ping(_) | Message::Pong(_) => {},
                    _ => break,
                }
            }
        }
    }
    let _ = timeout(Duration::from_secs(2), socket.send(Message::Close(None))).await;
    tracing::info!("Jogador desconectado do mundo");
}
