use std::sync::Arc;
use std::time::Instant;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteExecutor, SqlitePool};

use super::limit::{Attempt, Limiter};
use super::password::{self, NewPassword};
use super::session::{AdminSession, Delivery};
use super::token::{self, Token};
use super::{LoginResponse, StartedSession, start_session};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::client_network::ClientNetwork;
use crate::error::ApiError;
use crate::language::Language;
use crate::mail::Mailer;
use crate::users::{Email, Name, User, UserId};

const MAX_EMAILED_LINKS: u32 = 3;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(forgot))
        .routes(routes!(reset))
        .routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
struct ForgotPassword {
    email: Email,
}

#[utoipa::path(
    post,
    path = "/auth/password/forgot",
    request_body = ForgotPassword,
    responses((status = 202)),
)]
async fn forgot(
    State(db): State<SqlitePool>,
    State(mailer): State<Option<Arc<Mailer>>>,
    State(limiter): State<Arc<Limiter>>,
    ClientNetwork(network): ClientNetwork,
    Json(request): Json<ForgotPassword>,
) -> Result<StatusCode, ApiError> {
    let mailer = mailer.ok_or(ApiError::MailDisabled)?;
    limiter.count(&[Attempt::ResetFrom(network)], Instant::now())?;
    tokio::spawn(async move {
        if let Err(error) = send_link(&db, &mailer, request).await {
            tracing::error!("send password reset: {error:#}");
        }
    });
    Ok(StatusCode::ACCEPTED)
}

async fn send_link(
    db: &SqlitePool,
    mailer: &Mailer,
    ForgotPassword { email }: ForgotPassword,
) -> anyhow::Result<()> {
    let Some(user) = sqlx::query!(
        r#"SELECT id AS "id: UserId", name AS "name: Name", language AS "language: Language"
           FROM users WHERE email = ?"#,
        email
    )
    .fetch_optional(db)
    .await?
    else {
        return Ok(());
    };
    let token = Token::generate()?;
    let stored = sqlx::query!(
        "INSERT INTO password_resets (token_hash, user_id, emailed, expires_at)
         SELECT ?1, ?2, 1, unixepoch('now', '+1 hour')
         WHERE (SELECT count(*) FROM password_resets
                WHERE user_id = ?2 AND emailed AND expires_at > unixepoch()) < ?3",
        token.hash,
        user.id,
        MAX_EMAILED_LINKS
    )
    .execute(db)
    .await?;
    if stored.rows_affected() == 0 {
        return Ok(());
    }
    let sent = mailer
        .send_password_reset(&email, &user.name, &token.secret, user.language)
        .await;
    if sent.is_err() {
        sqlx::query!(
            "DELETE FROM password_resets WHERE token_hash = ?",
            token.hash
        )
        .execute(db)
        .await?;
    }
    sent
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct CreatedReset {
    token: String,
    expires_at: i64,
}

#[utoipa::path(
    post,
    path = "/users/{id}/password-reset",
    responses((status = 201, body = CreatedReset)),
)]
async fn create(
    _: AdminSession,
    State(db): State<SqlitePool>,
    Path(id): Path<UserId>,
) -> Result<(StatusCode, Json<CreatedReset>), ApiError> {
    Ok((StatusCode::CREATED, Json(issue(&db, id).await?)))
}

async fn issue(db: &SqlitePool, user_id: UserId) -> Result<CreatedReset, ApiError> {
    let token = Token::generate().map_err(anyhow::Error::from)?;
    let mut tx = db.begin().await?;
    sqlx::query!(
        "DELETE FROM password_resets WHERE user_id = ? AND NOT emailed",
        user_id
    )
    .execute(&mut *tx)
    .await?;
    let expires_at = sqlx::query_scalar!(
        "INSERT INTO password_resets (token_hash, user_id, emailed, expires_at)
         SELECT ?, id, 0, unixepoch('now', '+1 hour') FROM users WHERE id = ?
         RETURNING expires_at",
        token.hash,
        user_id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    tx.commit().await?;
    Ok(CreatedReset {
        token: token.secret,
        expires_at,
    })
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ResetPassword {
    token: String,
    new_password: NewPassword,
}

#[utoipa::path(
    post,
    path = "/auth/password/reset", params(("x-session" = inline(Option<Delivery>), Header)),
    request_body = ResetPassword,
    responses((status = 200, body = LoginResponse)),
)]
async fn reset(
    State(db): State<SqlitePool>,
    ClientNetwork(network): ClientNetwork,
    delivery: Delivery,
    Json(request): Json<ResetPassword>,
) -> Result<StartedSession, ApiError> {
    let user = redeem(&db, request).await?;
    Ok(start_session(&db, user, network, delivery).await?)
}

async fn redeem(db: &SqlitePool, request: ResetPassword) -> Result<User, ApiError> {
    let token_hash = token::hash(&request.token);
    let valid = sqlx::query_scalar!(
        r#"SELECT EXISTS(
             SELECT 1 FROM password_resets WHERE token_hash = ? AND expires_at > unixepoch()
           ) AS "exists: bool""#,
        token_hash
    )
    .fetch_one(db)
    .await?;
    if !valid {
        return Err(ApiError::NotFound);
    }
    let password_hash = request.new_password.hash().await?;
    let mut tx = db.begin().await?;
    let user_id = sqlx::query_scalar!(
        r#"DELETE FROM password_resets WHERE token_hash = ? RETURNING user_id AS "id: UserId""#,
        token_hash
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    delete_links(&mut *tx, user_id).await?;
    let user = password::store(&mut *tx, user_id, password_hash).await?;
    sqlx::query!("DELETE FROM sessions WHERE user_id = ?", user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(user)
}

pub async fn delete_links(db: impl SqliteExecutor<'_>, user_id: UserId) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM password_resets WHERE user_id = ?", user_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete_expired(db: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM password_resets WHERE expires_at <= unixepoch()")
        .execute(db)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::users::{self, FirstAdmin};

    #[tokio::test]
    async fn expired_links_cannot_be_used() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        let admin = FirstAdmin {
            email: "ada@example.org".parse().unwrap(),
            password: "correct horse".parse().unwrap(),
        };
        users::ensure_admin(&db, Some(admin)).await.unwrap();
        let id = sqlx::query_scalar("SELECT id FROM users")
            .fetch_one(&db)
            .await
            .unwrap();
        let redeem = |token| {
            redeem(
                &db,
                ResetPassword {
                    token,
                    new_password: "battery staple".parse().unwrap(),
                },
            )
        };

        let expired = issue(&db, id).await.ok().unwrap();
        sqlx::raw_sql("UPDATE password_resets SET expires_at = unixepoch()")
            .execute(&db)
            .await
            .unwrap();
        assert!(matches!(
            redeem(expired.token).await,
            Err(ApiError::NotFound)
        ));

        let fresh = issue(&db, id).await.ok().unwrap();
        assert!(redeem(fresh.token).await.is_ok());
    }
}
