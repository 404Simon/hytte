pub mod known_networks;
pub mod limit;
pub mod password;
mod reset;
pub mod session;
pub mod token;

use std::sync::Arc;
use std::time::Instant;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::client_network::ClientNetwork;
use crate::error::ApiError;
use crate::language::Language;
use crate::users::{Email, Name, Role, User, UserId};
use limit::{Attempt, Limiter};
use password::NewPassword;
use session::{Delivery, Session, SetCookie};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(login))
        .routes(routes!(logout))
        .routes(routes!(me, change_profile))
        .routes(routes!(change_password))
        .merge(reset::router())
}

#[derive(Deserialize, ToSchema)]
struct LoginRequest {
    email: Email,
    password: String,
}

#[derive(Serialize, ToSchema)]
pub struct LoginResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    token: Option<String>,
    user: User,
}

#[utoipa::path(
    post,
    path = "/auth/login", params(("x-session" = inline(Option<Delivery>), Header)),
    request_body = LoginRequest,
    responses((status = 200, body = LoginResponse)),
)]
async fn login(
    State(db): State<SqlitePool>,
    State(limiter): State<Arc<Limiter>>,
    ClientNetwork(network): ClientNetwork,
    delivery: Delivery,
    Json(request): Json<LoginRequest>,
) -> Result<StartedSession, ApiError> {
    let mut attempts = vec![Attempt::PasswordFrom(network)];
    if !known_networks::is_known(&db, &request.email, network).await? {
        attempts.push(Attempt::LoginTo(request.email.clone()));
    }
    limiter.count(&attempts, Instant::now())?;
    let account = sqlx::query!(
        r#"SELECT id AS "id: UserId", email AS "email: Email", name AS "name: Name", role AS "role: Role", language AS "language: Language", password_hash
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
    limiter.forgive(&attempts);
    let user = User {
        id: account.id,
        email: account.email,
        name: account.name,
        role: account.role,
        language: account.language,
    };
    Ok(start_session(&db, user, network, delivery).await?)
}

pub type StartedSession = (Option<SetCookie>, Json<LoginResponse>);

pub async fn start_session(
    db: &SqlitePool,
    user: User,
    network: IpNet,
    delivery: Delivery,
) -> anyhow::Result<StartedSession> {
    known_networks::remember(db, user.id, network).await?;
    let token = session::create(db, user.id).await?;
    let (cookie, token) = match delivery {
        Delivery::Token => (None, Some(token)),
        Delivery::Cookie => (Some(session::cookie(&token)), None),
    };
    Ok((cookie, Json(LoginResponse { token, user })))
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ChangePassword {
    current_password: String,
    new_password: NewPassword,
}

#[utoipa::path(
    post,
    path = "/auth/password",
    request_body = ChangePassword,
    responses((status = 204)),
)]
async fn change_password(
    session: Session,
    State(db): State<SqlitePool>,
    State(limiter): State<Arc<Limiter>>,
    ClientNetwork(network): ClientNetwork,
    Json(request): Json<ChangePassword>,
) -> Result<StatusCode, ApiError> {
    let attempts = [
        Attempt::PasswordFrom(network),
        Attempt::PasswordChange(session.user.id),
    ];
    limiter.count(&attempts, Instant::now())?;
    let current_hash = sqlx::query_scalar!(
        "SELECT password_hash FROM users WHERE id = ?",
        session.user.id
    )
    .fetch_one(&db)
    .await?;
    if !password::verify(request.current_password, current_hash).await? {
        return Err(ApiError::Forbidden);
    }
    limiter.forgive(&attempts);
    let new_hash = request.new_password.hash().await?;
    let mut tx = db.begin().await?;
    password::store(&mut *tx, session.user.id, new_hash).await?;
    sqlx::query!(
        "DELETE FROM password_resets WHERE user_id = ?",
        session.user.id
    )
    .execute(&mut *tx)
    .await?;
    session.delete_others(&mut *tx).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/auth/logout", responses((status = 204)))]
async fn logout(
    State(db): State<SqlitePool>,
    session: Session,
) -> Result<(StatusCode, SetCookie), ApiError> {
    session.delete(&db).await?;
    Ok((StatusCode::NO_CONTENT, session::expired_cookie()))
}

#[utoipa::path(get, path = "/auth/me", responses((status = 200, body = User)))]
async fn me(session: Session) -> Json<User> {
    Json(session.user)
}

#[derive(Deserialize, ToSchema)]
struct ChangeProfile {
    language: Language,
}

#[utoipa::path(patch, path = "/auth/me", request_body = ChangeProfile, responses((status = 204)))]
async fn change_profile(
    session: Session,
    State(db): State<SqlitePool>,
    Json(ChangeProfile { language }): Json<ChangeProfile>,
) -> Result<StatusCode, ApiError> {
    sqlx::query!(
        "UPDATE users SET language = ? WHERE id = ?",
        language,
        session.user.id
    )
    .execute(&db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
