pub mod limit;
pub mod password;
pub mod session;
pub mod token;

use std::sync::Arc;
use std::time::Instant;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::app::AppState;
use crate::client_ip::ClientIp;
use crate::error::ApiError;
use crate::users::{Email, Name, Role, User, UserId};
use limit::{Blocked, LoginLimit};
use session::Session;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
}

#[derive(Deserialize)]
struct LoginRequest {
    email: Email,
    password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    token: String,
    user: User,
}

async fn login(
    State(db): State<SqlitePool>,
    State(limit): State<Arc<LoginLimit>>,
    ClientIp(client): ClientIp,
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    limit
        .count_failure(client, Instant::now())
        .map_err(|Blocked { retry_after }| ApiError::TooManyRequests { retry_after })?;
    let account = sqlx::query!(
        r#"SELECT id AS "id: UserId", email AS "email: Email", name AS "name: Name", role AS "role: Role", password_hash
           FROM users WHERE email = ?"#,
        request.email
    )
    .fetch_optional(&db)
    .await?;
    let Some(account) = account else {
        password::verify_nobody(request.password).await?;
        return Err(ApiError::Unauthorized);
    };
    if !password::verify(request.password, account.password_hash).await? {
        return Err(ApiError::Unauthorized);
    }
    limit.forgive_failure(client);
    let user = User {
        id: account.id,
        email: account.email,
        name: account.name,
        role: account.role,
    };
    Ok(Json(start_session(&db, user).await?))
}

pub async fn start_session(db: &SqlitePool, user: User) -> anyhow::Result<LoginResponse> {
    let token = session::create(db, user.id).await?;
    Ok(LoginResponse { token, user })
}

async fn logout(State(db): State<SqlitePool>, session: Session) -> Result<StatusCode, ApiError> {
    session.delete(&db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn me(session: Session) -> Json<User> {
    Json(session.user)
}
