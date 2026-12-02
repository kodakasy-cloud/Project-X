use axum::{
    Extension,
    extract::{State, WebSocketUpgrade},
    http::{HeaderMap, StatusCode, header},
    response::Response,
};
use std::time::Duration;
use tokio::time::timeout;
mod connection;
use crate::auth::{AuthState, cookie};

fn valid_origin(headers: &HeaderMap) -> bool {
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    matches!(
        (host, origin),
        (Some("127.0.0.1:3100"), Some("http://127.0.0.1:3100"))
            | (Some("localhost:3100"), Some("http://localhost:3100"))
    )
}

pub async fn upgrade(
    State(state): State<AuthState>,
    Extension(feed): Extension<crate::simulation::Feed>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, StatusCode> {
    if !valid_origin(&headers) {
        tracing::warn!("WebSocket recusado: origem invalida");
        return Err(StatusCode::FORBIDDEN);
    }
    let hash = cookie(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let db = state.database.ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let permit = state
        .sockets
        .try_acquire_owned()
        .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    let username = timeout(Duration::from_secs(3), db.session_user(&hash))
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let player = match feed.join_saved(username, &db).await {
        Ok(Some(player)) => player,
        Ok(None) => {
            tracing::warn!(
                "Entrada no mundo recusada: conta ja conectada, capacidade ou encerramento"
            );
            return Err(StatusCode::CONFLICT);
        }
        Err(status) => {
            tracing::warn!(%status, "Falha ao recuperar personagem");
            return Err(status);
        }
    };
    Ok(ws
        .max_message_size(1024)
        .max_frame_size(1024)
        .on_upgrade(move |socket| async move {
            let _permit = permit;
            connection::connection(socket, db, hash, player).await;
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use project_x_protocol::ClientMessage;
    #[test]
    fn origin_must_match() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, "127.0.0.1:3100".parse().unwrap());
        assert!(!valid_origin(&headers));
        headers.insert(header::ORIGIN, "http://localhost:3100".parse().unwrap());
        assert!(!valid_origin(&headers));
        headers.insert(header::ORIGIN, "http://127.0.0.1:3100".parse().unwrap());
        assert!(valid_origin(&headers));
    }
    #[test]
    fn protocol_rejects_unknown_messages() {
        assert!(serde_json::from_str::<ClientMessage>(r#"{"type":"ping","nonce":1}"#).is_ok());
        assert!(
            serde_json::from_str::<ClientMessage>(r#"{"type":"ping","nonce":1,"extra":true}"#)
                .is_err()
        );
        assert!(serde_json::from_str::<ClientMessage>(r#"{"type":"move"}"#).is_err());
    }
}
