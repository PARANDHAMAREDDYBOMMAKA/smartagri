use axum::{
    Json,
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::crypto;
use crate::{
    AppState,
    error::{AppError, Result},
};

const COOKIE: &str = "session";
const DAYS: i32 = 30;

pub struct SessionStore {
    db: PgPool,
}

impl SessionStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    async fn create(&self, user_id: Uuid) -> Result<String> {
        let token = crypto::new_token();
        sqlx::query(
            "INSERT INTO sessions (token_hash, user_id, expires_at)
             VALUES ($1, $2, now() + make_interval(days => $3))",
        )
        .bind(crypto::sha256(&token))
        .bind(user_id)
        .bind(DAYS)
        .execute(&self.db)
        .await?;
        Ok(token)
    }

    async fn owner(&self, token_hash: &str) -> Result<Option<Uuid>> {
        Ok(sqlx::query_scalar(
            "SELECT user_id FROM sessions WHERE token_hash = $1 AND expires_at > now()",
        )
        .bind(token_hash)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn end(&self, token_hash: &str) -> Result<()> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(token_hash)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn end_all(&self, user_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM sessions WHERE user_id = $1")
            .bind(user_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

pub struct Session {
    pub user_id: Uuid,
    pub token_hash: String,
}

fn signed_out() -> AppError {
    AppError::User(StatusCode::UNAUTHORIZED, "Sign in to continue.")
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

fn cookie_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|c| c.trim().strip_prefix(COOKIE)?.strip_prefix('='))
}

fn from_our_website(state: &AppState, parts: &Parts) -> bool {
    parts
        .headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|origin| state.config.web_origins.iter().any(|o| o == origin))
}

impl FromRequestParts<AppState> for Session {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self> {
        let token = match bearer_token(&parts.headers) {
            Some(token) => token,
            None if parts.method == Method::GET || from_our_website(state, parts) => {
                cookie_token(&parts.headers).ok_or_else(signed_out)?
            }
            None => return Err(signed_out()),
        };
        let token_hash = crypto::sha256(token);
        let user_id = state
            .sessions
            .owner(&token_hash)
            .await?
            .ok_or_else(signed_out)?;
        Ok(Self {
            user_id,
            token_hash,
        })
    }
}

impl OptionalFromRequestParts<AppState> for Session {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Option<Self>> {
        match <Self as FromRequestParts<AppState>>::from_request_parts(parts, state).await {
            Ok(session) => Ok(Some(session)),
            Err(AppError::User(..)) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

fn cookie(state: &AppState, value: &str, max_age: i64) -> HeaderValue {
    let secure = if state.config.production {
        "; Secure"
    } else {
        ""
    };
    HeaderValue::from_str(&format!(
        "{COOKIE}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}"
    ))
    .expect("cookie is ASCII")
}

pub async fn start(state: &AppState, headers: &HeaderMap, user_id: Uuid) -> Result<Response> {
    let token = state.sessions.create(user_id).await?;
    if headers.get("x-client").is_some_and(|v| v == "native") {
        return Ok(Json(json!({ "token": token })).into_response());
    }
    let mut response = Json(json!({ "token": null })).into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        cookie(state, &token, i64::from(DAYS) * 86_400),
    );
    Ok(response)
}

pub fn cleared(state: &AppState) -> Response {
    let mut response = Json(json!({ "ok": true })).into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, cookie(state, "", 0));
    response
}
