pub mod password;
mod session;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::error::ApiError;
use crate::users::{Email, Role, User, UserId};
use session::Session;

pub fn router() -> Router<SqlitePool> {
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
struct LoginResponse {
    token: String,
    user: User,
}

async fn login(
    State(db): State<SqlitePool>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let account = sqlx::query!(
        r#"SELECT id AS "id: UserId", email AS "email: Email", name, role AS "role: Role", password_hash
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
    let token = session::create(&db, account.id).await?;
    Ok(Json(LoginResponse {
        token,
        user: User {
            id: account.id,
            email: account.email,
            name: account.name,
            role: account.role,
        },
    }))
}

async fn logout(State(db): State<SqlitePool>, session: Session) -> Result<StatusCode, ApiError> {
    session.delete(&db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn me(session: Session) -> Json<User> {
    Json(session.user)
}
