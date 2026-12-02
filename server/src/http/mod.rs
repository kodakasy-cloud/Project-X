mod assets;

use axum::extract::{DefaultBodyLimit, State};
use axum::{
    Json, Router,
    http::StatusCode,
    middleware,
    routing::{get, post},
};
use project_x_persistence::Database;
use project_x_protocol::{API_VERSION, WorldStatus};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn router(database: Option<Database>, feed: crate::simulation::Feed) -> Router {
    Router::new()
        .route("/", get(assets::index))
        .route("/styles.css", get(assets::styles))
        .route("/app.js", get(assets::app))
        .route("/graphics.js", get(assets::graphics))
        .route("/graphics.css", get(assets::graphics_styles))
        .route("/api/v1/network", get(crate::network::upgrade))
        .route("/api/v1/health", get(|| async { "ok" }))
        .route("/api/v1/world", get(world))
        .route("/api/v1/simulation", get(crate::simulation::status))
        .route("/api/v1/ready", get(ready))
        .route("/api/v1/accounts/register", post(crate::auth::register))
        .route("/api/v1/accounts/login", post(crate::auth::login))
        .route("/api/v1/accounts/logout", post(crate::auth::logout))
        .route("/api/v1/accounts/me", get(crate::auth::me))
        .with_state(crate::auth::AuthState::new(database))
        .layer(axum::Extension(feed))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(middleware::from_fn(project_x_security::headers))
}
async fn world() -> Result<Json<WorldStatus>, StatusCode> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_secs();
    let time = project_x_game_core::world::world_time(seconds);
    Ok(Json(WorldStatus {
        api_version: API_VERSION,
        version: env!("CARGO_PKG_VERSION").into(),
        day: time.day,
        second_of_day: time.second_of_day,
    }))
}

async fn ready(State(database): State<crate::auth::AuthState>) -> (StatusCode, &'static str) {
    match database.database {
        Some(db) if db.healthy().await => (StatusCode::OK, "database ready"),
        _ => (StatusCode::SERVICE_UNAVAILABLE, "database unavailable"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn test_router() -> Router {
        let (feed, _task) = crate::simulation::start();
        router(None, feed)
    }

    #[tokio::test]
    async fn embedded_client_assets_and_map() {
        for (path, mime, marker) in [
            ("/", "text/html", "world-view"),
            ("/app.js", "text/javascript", "setNetworkAccount"),
            ("/graphics.js", "text/javascript", "const PX_MAP ="),
            ("/styles.css", "text/css", "body"),
            ("/graphics.css", "text/css", "performance-hud"),
        ] {
            let response = test_router()
                .oneshot(
                    Request::builder()
                        .header("host", "127.0.0.1:3100")
                        .uri(path)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert!(
                response.headers()["content-type"]
                    .to_str()
                    .unwrap()
                    .starts_with(mime)
            );
            let bytes = axum::body::to_bytes(response.into_body(), 128 * 1024)
                .await
                .unwrap();
            let text = std::str::from_utf8(&bytes).unwrap();
            assert!(text.contains(marker));
            if path == "/graphics.js" {
                let json = text
                    .lines()
                    .next()
                    .unwrap()
                    .strip_prefix("const PX_MAP = ")
                    .unwrap()
                    .strip_suffix(';')
                    .unwrap();
                let map: serde_json::Value = serde_json::from_str(json).unwrap();
                assert_eq!(
                    map["width"].as_f64(),
                    Some(f64::from(project_x_game_core::world::map::WIDTH))
                );
                assert_eq!(
                    map["height"].as_f64(),
                    Some(f64::from(project_x_game_core::world::map::HEIGHT))
                );
                assert_eq!(
                    map["solids"].as_array().unwrap().len(),
                    project_x_game_core::world::map::SOLIDS.len()
                );
            }
        }
    }

    #[tokio::test]
    async fn simulation_endpoint_returns_snapshot() {
        let response = test_router()
            .oneshot(
                Request::builder()
                    .header("host", "127.0.0.1:3100")
                    .uri("/api/v1/simulation")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let data: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(data["target_tps"].as_u64(), Some(20));
        assert_eq!(data["region_count"].as_u64(), Some(1));
        assert_eq!(data["entity_count"].as_u64(), Some(3));
    }

    #[tokio::test]
    async fn health_and_headers() {
        let response = test_router()
            .oneshot(
                Request::builder()
                    .header("host", "127.0.0.1:3100")
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    }

    #[tokio::test]
    async fn registration_requires_database_and_csrf_header() {
        for (marker, expected) in [
            ("0", StatusCode::FORBIDDEN),
            ("1", StatusCode::SERVICE_UNAVAILABLE),
        ] {
            let response = test_router()
                .oneshot(
                    Request::builder()
                        .header("host", "127.0.0.1:3100")
                        .header("content-type", "application/json")
                        .header("x-project-x-request", marker)
                        .method("POST")
                        .uri("/api/v1/accounts/register")
                        .body(Body::from(
                            r#"{"username":"player","password":"long password example"}"#,
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
        }
    }
    #[tokio::test]
    async fn readiness_without_database() {
        let response = test_router()
            .oneshot(
                Request::builder()
                    .header("host", "127.0.0.1:3100")
                    .uri("/api/v1/ready")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
