use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use project_x_persistence::Database;
use project_x_security::auth as crypto;
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AuthState {
    pub database: Option<Database>,
    limit: Arc<Mutex<(Instant, u32)>>,
    workers: Arc<Semaphore>,
    pub(crate) sockets: Arc<Semaphore>,
}
impl AuthState {
    pub fn new(database: Option<Database>) -> Self {
        Self {
            database,
            limit: Arc::new(Mutex::new((Instant::now(), 0))),
            workers: Arc::new(Semaphore::new(2)),
            sockets: Arc::new(Semaphore::new(32)),
        }
    }
    fn permit(&self) -> Result<tokio::sync::OwnedSemaphorePermit, StatusCode> {
        let permit = self
            .workers
            .clone()
            .try_acquire_owned()
            .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
        let mut limit = self
            .limit
            .lock()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        if limit.0.elapsed() >= Duration::from_secs(60) {
            *limit = (Instant::now(), 0);
        }
        if limit.1 >= 12 {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        limit.1 += 1;
        Ok(permit)
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credentials {
    username: String,
    password: String,
}
#[derive(Serialize)]
pub struct User {
    username: String,
    role: String,
}
fn internal<T>(_: T) -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}
fn db(state: &AuthState) -> Result<&Database, StatusCode> {
    state
        .database
        .as_ref()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)
}
fn mutation(headers: &HeaderMap) -> Result<(), StatusCode> {
    if headers
        .get("x-project-x-request")
        .and_then(|v| v.to_str().ok())
        != Some("1")
    {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(())
}
pub(crate) fn cookie(headers: &HeaderMap) -> Option<[u8; 32]> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    let mut matches = raw
        .split(';')
        .filter_map(|part| part.trim().strip_prefix("px_session="));
    let token = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    crypto::token_hash(token)
}
fn session_response(token: &str, max_age: u32) -> Result<Response, StatusCode> {
    let mut response = StatusCode::NO_CONTENT.into_response();
    let value = HeaderValue::from_str(&format!(
        "px_session={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={max_age}"
    ))
    .map_err(internal)?;
    response.headers_mut().insert(header::SET_COOKIE, value);
    Ok(response)
}
pub async fn register(
    State(state): State<AuthState>,
    headers: HeaderMap,
    Json(input): Json<Credentials>,
) -> Result<StatusCode, StatusCode> {
    mutation(&headers)?;
    let database = db(&state)?;
    let username = crypto::username(&input.username).ok_or(StatusCode::BAD_REQUEST)?;
    if !crypto::valid_password(&input.password) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let permit = state.permit()?;
    let hash = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        crypto::hash_password(&input.password).map_err(|_| ())
    })
    .await
    .map_err(internal)?
    .map_err(internal)?;
    if !database
        .create_account(&username, &hash)
        .await
        .map_err(internal)?
    {
        return Err(StatusCode::CONFLICT);
    }
    Ok(StatusCode::CREATED)
}
pub async fn login(
    State(state): State<AuthState>,
    headers: HeaderMap,
    Json(input): Json<Credentials>,
) -> Result<Response, StatusCode> {
    mutation(&headers)?;
    let database = db(&state)?;
    let username = crypto::username(&input.username).ok_or(StatusCode::UNAUTHORIZED)?;
    if input.password.is_empty() || input.password.len() > 256 {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let permit = state.permit()?;
    let credentials = database.credentials(&username).await.map_err(internal)?;
    let account = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        match credentials {
            Some((id, hash)) => crypto::verify_password(&input.password, &hash).then_some(id),
            None => {
                let _ = crypto::hash_password(&input.password);
                None
            }
        }
    })
    .await
    .map_err(internal)?
    .ok_or(StatusCode::UNAUTHORIZED)?;
    let token = crypto::new_token().map_err(internal)?;
    let hash = crypto::token_hash(&token).ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    if let Some(old) = cookie(&headers) {
        database.revoke_session(&old).await.map_err(internal)?;
    }
    database
        .create_session(account, &hash)
        .await
        .map_err(internal)?;
    session_response(&token, 43200)
}
pub async fn me(
    State(state): State<AuthState>,
    headers: HeaderMap,
) -> Result<Json<User>, StatusCode> {
    let database = db(&state)?;
    let hash = cookie(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let (username, role) = database
        .session_profile(&hash)
        .await
        .map_err(internal)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    Ok(Json(User { username, role }))
}
pub async fn logout(
    State(state): State<AuthState>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    mutation(&headers)?;
    let database = db(&state)?;
    if let Some(hash) = cookie(&headers) {
        database.revoke_session(&hash).await.map_err(internal)?;
    }
    session_response("", 0)
}
