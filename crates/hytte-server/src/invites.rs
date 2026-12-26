use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::password::NewPassword;
use crate::auth::session::AdminSession;
use crate::auth::token::{self, Token};
use crate::auth::{self, LoginResponse};
use crate::error::ApiError;
use crate::mail::{Language, Mailer};
use crate::users::{self, Email, Name, Role, User};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/invites", get(list).post(create))
        .route("/invites/{id}", delete(revoke))
        .route("/invites/accept", post(accept))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
struct InviteId(Uuid);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Invite {
    id: InviteId,
    email: Option<Email>,
    expires_at: i64,
}

#[derive(Serialize)]
struct CreatedInvite {
    token: String,
    #[serde(flatten)]
    invite: Invite,
}

#[derive(Deserialize)]
struct EmailInvite {
    email: Email,
    language: Language,
}

#[derive(Deserialize)]
struct AcceptInvite {
    token: String,
    email: Email,
    name: Name,
    password: NewPassword,
}

async fn list(
    _: AdminSession,
    State(db): State<SqlitePool>,
) -> Result<Json<Vec<Invite>>, ApiError> {
    let invites = sqlx::query_as!(
        Invite,
        r#"SELECT id AS "id: InviteId", email AS "email: Email", expires_at FROM invites
           WHERE expires_at > unixepoch() ORDER BY expires_at"#
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(invites))
}

async fn create(
    AdminSession(admin): AdminSession,
    State(db): State<SqlitePool>,
    State(mailer): State<Option<Arc<Mailer>>>,
    request: Option<Json<EmailInvite>>,
) -> Result<(StatusCode, Json<CreatedInvite>), ApiError> {
    let token = Token::generate().map_err(anyhow::Error::from)?;
    let email = match request {
        None => None,
        Some(Json(EmailInvite { email, language })) => {
            let mailer = mailer.ok_or(ApiError::MailDisabled)?;
            if users::exists(&db, &email).await? {
                return Err(ApiError::Conflict);
            }
            mailer
                .send_invite(&email, &admin.name, &token.secret, language)
                .await
                .map_err(ApiError::MailFailed)?;
            Some(email)
        }
    };
    let invite = insert(&db, token, email).await?;
    Ok((StatusCode::CREATED, Json(invite)))
}

async fn revoke(
    _: AdminSession,
    State(db): State<SqlitePool>,
    Path(id): Path<InviteId>,
) -> Result<StatusCode, ApiError> {
    let deleted = sqlx::query!("DELETE FROM invites WHERE id = ?", id)
        .execute(&db)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn accept(
    State(db): State<SqlitePool>,
    Json(request): Json<AcceptInvite>,
) -> Result<(StatusCode, Json<LoginResponse>), ApiError> {
    let user = redeem(&db, request).await?;
    let response = auth::start_session(&db, user).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

async fn insert(
    db: &SqlitePool,
    token: Token,
    email: Option<Email>,
) -> sqlx::Result<CreatedInvite> {
    let id = InviteId(Uuid::now_v7());
    let expires_at = sqlx::query_scalar!(
        r#"INSERT INTO invites (id, token_hash, email, expires_at)
           VALUES (?, ?, ?, unixepoch('now', '+7 days')) RETURNING expires_at"#,
        id,
        token.hash,
        email
    )
    .fetch_one(db)
    .await?;
    Ok(CreatedInvite {
        token: token.secret,
        invite: Invite {
            id,
            email,
            expires_at,
        },
    })
}

async fn redeem(db: &SqlitePool, request: AcceptInvite) -> Result<User, ApiError> {
    let token_hash = token::hash(&request.token);
    let valid = sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM invites WHERE token_hash = ? AND expires_at > unixepoch())
           AS "exists: bool""#,
        token_hash
    )
    .fetch_one(db)
    .await?;
    if !valid {
        return Err(ApiError::NotFound);
    }
    let password_hash = request.password.hash().await?;
    let mut tx = db.begin().await?;
    let deleted = sqlx::query!("DELETE FROM invites WHERE token_hash = ?", token_hash)
        .execute(&mut *tx)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    let user = users::insert(
        &mut *tx,
        request.email,
        request.name,
        password_hash,
        Role::Member,
    )
    .await?;
    tx.commit().await?;
    Ok(user)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn expired_invites_cannot_be_used() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        let accept = |invite: CreatedInvite| AcceptInvite {
            token: invite.token,
            email: "bob@example.org".parse().unwrap(),
            name: "Bob".parse().unwrap(),
            password: "correct horse".parse().unwrap(),
        };

        let issue = || insert(&db, Token::generate().unwrap(), None);

        let expired = issue().await.unwrap();
        sqlx::raw_sql("UPDATE invites SET expires_at = unixepoch()")
            .execute(&db)
            .await
            .unwrap();
        let fresh = issue().await.unwrap();

        assert!(matches!(
            redeem(&db, accept(expired)).await,
            Err(ApiError::NotFound)
        ));
        assert!(redeem(&db, accept(fresh)).await.is_ok());
    }
}
