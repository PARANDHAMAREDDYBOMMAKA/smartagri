pub mod codes;
mod crypto;
mod input;
pub mod session;
pub mod users;

use std::time::Duration;

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    AppState,
    emails::Email,
    error::{AppError, Result, bad},
};
use codes::{CODE_MINUTES, NewCode};
use session::Session;

const MINUTE: Duration = Duration::from_secs(60);

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/sign-up", post(sign_up))
        .route("/auth/verify", post(verify))
        .route("/auth/sign-in", post(sign_in))
        .route("/auth/forgot", post(forgot))
        .route("/auth/reset", post(reset))
        .route("/auth/sign-out", post(sign_out))
        .route("/auth/sign-out-everywhere", post(sign_out_everywhere))
        .route("/me", get(me).delete(delete_account))
}

fn client_ip<'a>(state: &AppState, headers: &'a HeaderMap) -> &'a str {
    if !state.config.production {
        return "local";
    }
    let header = |name| headers.get(name).and_then(|v| v.to_str().ok());
    let from_edge = match (&state.config.edge_secret, header("x-edge-secret")) {
        (Some(secret), Some(given)) => crypto::same(secret, given),
        _ => false,
    };
    let name = if from_edge {
        "x-client-ip"
    } else {
        "cf-connecting-ip"
    };
    header(name).unwrap_or("unknown")
}

fn send_in_background(state: &AppState, to: String, email: Email) {
    let sender = state.email.clone();
    tokio::spawn(async move { sender.send_or_log(&to, &email).await });
}

async fn limit_codes(state: &AppState, ip_key: &str, email: &str) -> Result<()> {
    let email_key = format!("codes:{}", crypto::sha256(email));
    tokio::try_join!(
        state.redis.limit(ip_key, 20, 60 * MINUTE),
        state.redis.limit(&email_key, 5, 60 * MINUTE)
    )?;
    Ok(())
}

async fn limit_guesses(state: &AppState, headers: &HeaderMap) -> Result<()> {
    let key = format!("verify:{}", client_ip(state, headers));
    state.redis.limit(&key, 40, 15 * MINUTE).await
}

#[derive(Deserialize)]
struct SignUp {
    name: String,
    email: String,
    password: String,
}

async fn sign_up(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(form): Json<SignUp>,
) -> Result<Json<Value>> {
    let name = input::clean_name(&form.name)?;
    let email = input::clean_email(&form.email)?;
    input::check_password(&form.password)?;
    let ip_key = format!("signup:ip:{}", client_ip(&state, &headers));
    limit_codes(&state, &ip_key, &email).await?;

    let (password_hash, exists) = tokio::try_join!(
        crypto::hash_password(form.password),
        state.users.exists(&email)
    )?;
    let (id, code) = state
        .codes
        .create(NewCode {
            kind: "signup",
            email: &email,
            name: Some(name),
            password_hash: Some(&password_hash),
        })
        .await?;
    let message = if exists {
        Email::existing_account()
    } else {
        Email::sign_up_code(&code, CODE_MINUTES)
    };
    send_in_background(&state, email, message);
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
struct Verify {
    id: Uuid,
    code: String,
}

async fn verify(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(form): Json<Verify>,
) -> Result<Response> {
    limit_guesses(&state, &headers).await?;
    let signup = state.codes.redeem(form.id, "signup", &form.code).await?;
    let user_id = state
        .users
        .create(
            signup.name.as_deref(),
            &signup.email,
            signup.password_hash.as_deref(),
        )
        .await?
        .ok_or(bad("This email already has an account. Sign in instead."))?;
    session::start(&state, &headers, user_id).await
}

#[derive(Deserialize)]
struct SignIn {
    email: String,
    password: String,
}

fn wrong_sign_in() -> AppError {
    AppError::User(
        StatusCode::UNAUTHORIZED,
        "That email and password don't match. Check both and try again.",
    )
}

async fn sign_in(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(form): Json<SignIn>,
) -> Result<Response> {
    let email = input::clean_email(&form.email)?;
    if form.password.chars().count() > input::MAX_PASSWORD {
        return Err(wrong_sign_in());
    }
    let ip = client_ip(&state, &headers);
    let ip_key = format!("signin:ip:{ip}");
    let account_key = format!("signin:{}:{ip}", crypto::sha256(&email));
    tokio::try_join!(
        state.redis.limit(&ip_key, 50, 15 * MINUTE),
        state.redis.limit(&account_key, 8, 15 * MINUTE)
    )?;

    let (id, hash) = state.users.credentials(&email).await?.unzip();
    match (crypto::verify_password(form.password, hash).await?, id) {
        (true, Some(id)) => session::start(&state, &headers, id).await,
        _ => Err(wrong_sign_in()),
    }
}

#[derive(Deserialize)]
struct Forgot {
    email: String,
}

async fn forgot(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(form): Json<Forgot>,
) -> Result<Json<Value>> {
    let email = input::clean_email(&form.email)?;
    let ip_key = format!("forgot:ip:{}", client_ip(&state, &headers));
    limit_codes(&state, &ip_key, &email).await?;
    let new_code = NewCode {
        kind: "reset",
        email: &email,
        name: None,
        password_hash: None,
    };
    let (exists, (id, code)) =
        tokio::try_join!(state.users.exists(&email), state.codes.create(new_code))?;
    if exists {
        let message = Email::reset_code(&code, CODE_MINUTES);
        send_in_background(&state, email, message);
    }
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
struct Reset {
    id: Uuid,
    code: String,
    password: String,
}

async fn reset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(form): Json<Reset>,
) -> Result<Response> {
    input::check_password(&form.password)?;
    limit_guesses(&state, &headers).await?;
    let request = state.codes.redeem(form.id, "reset", &form.code).await?;
    let hash = crypto::hash_password(form.password).await?;
    let user_id = state
        .users
        .reset_password(&request.email, &hash)
        .await?
        .ok_or(bad(
            "That code is wrong or has expired. Ask for a new code.",
        ))?;
    session::start(&state, &headers, user_id).await
}

async fn sign_out(State(state): State<AppState>, session: Option<Session>) -> Result<Response> {
    if let Some(session) = session {
        state.sessions.end(&session.token_hash).await?;
    }
    Ok(session::cleared(&state))
}

async fn sign_out_everywhere(State(state): State<AppState>, session: Session) -> Result<Response> {
    state.sessions.end_all(session.user_id).await?;
    Ok(session::cleared(&state))
}

async fn me(State(state): State<AppState>, session: Session) -> Result<Json<Value>> {
    Ok(Json(state.users.profile(session.user_id).await?))
}

#[derive(Deserialize)]
struct DeleteAccount {
    password: String,
}

async fn delete_account(
    State(state): State<AppState>,
    session: Session,
    Json(form): Json<DeleteAccount>,
) -> Result<Response> {
    let key = format!("delete:{}", session.user_id);
    state.redis.limit(&key, 5, 15 * MINUTE).await?;
    let hash = state.users.password_hash(session.user_id).await?;
    if !crypto::verify_password(form.password, Some(hash)).await? {
        return Err(bad("That password is wrong. Your account was not deleted."));
    }
    state.users.delete(session.user_id).await?;
    Ok(session::cleared(&state))
}
