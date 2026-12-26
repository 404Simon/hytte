use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use sqlx::{SqliteExecutor, SqlitePool};

use super::token::{self, Token};
use crate::app::AppState;
use crate::error::ApiError;
use crate::projects::ProjectId;
use crate::users::{Email, Name, Role, User, UserId};

pub struct Session {
    pub user: User,
    token_hash: Vec<u8>,
}

impl Session {
    pub async fn delete(self, db: &SqlitePool) -> sqlx::Result<()> {
        sqlx::query!("DELETE FROM sessions WHERE token_hash = ?", self.token_hash)
            .execute(db)
            .await?;
        Ok(())
    }

    pub async fn delete_others(&self, db: impl SqliteExecutor<'_>) -> sqlx::Result<()> {
        sqlx::query!(
            "DELETE FROM sessions WHERE user_id = ? AND token_hash <> ?",
            self.user.id,
            self.token_hash
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn is_active(&self, db: &SqlitePool) -> sqlx::Result<bool> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM sessions WHERE token_hash = ?) AS "exists: bool""#,
            self.token_hash
        )
        .fetch_one(db)
        .await
    }

    pub async fn is_member(
        &self,
        db: &SqlitePool,
        project_id: ProjectId,
    ) -> sqlx::Result<Option<bool>> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS(
                 SELECT 1 FROM project_members
                 WHERE project_id = ? AND project_members.user_id = sessions.user_id
               ) AS "exists: bool" FROM sessions WHERE token_hash = ?"#,
            project_id,
            self.token_hash
        )
        .fetch_optional(db)
        .await
    }
}

impl FromRequestParts<AppState> for Session {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let secret = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok()?.strip_prefix("Bearer "))
            .ok_or(ApiError::Unauthorized)?;
        let token_hash = token::hash(secret);
        let user = sqlx::query_as!(
            User,
            r#"SELECT id AS "id: UserId", email AS "email: Email", name AS "name: Name", role AS "role: Role"
               FROM sessions JOIN users ON users.id = user_id WHERE token_hash = ?"#,
            token_hash
        )
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::Unauthorized)?;
        Ok(Self { user, token_hash })
    }
}

pub struct AdminSession(pub User);

impl FromRequestParts<AppState> for AdminSession {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let session = Session::from_request_parts(parts, state).await?;
        match session.user.role {
            Role::Admin => Ok(Self(session.user)),
            Role::Member => Err(ApiError::Forbidden),
        }
    }
}

pub async fn create(db: &SqlitePool, user_id: UserId) -> anyhow::Result<String> {
    let token = Token::generate()?;
    sqlx::query!(
        "INSERT INTO sessions (token_hash, user_id) VALUES (?, ?)",
        token.hash,
        user_id
    )
    .execute(db)
    .await?;
    Ok(token.secret)
}
