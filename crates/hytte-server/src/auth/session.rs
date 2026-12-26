use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

use crate::app::AppState;
use crate::error::ApiError;
use crate::users::{Email, Role, User, UserId};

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
}

impl FromRequestParts<AppState> for Session {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok()?.strip_prefix("Bearer "))
            .ok_or(ApiError::Unauthorized)?;
        let token_hash = hash(token);
        let user = sqlx::query_as!(
            User,
            r#"SELECT id AS "id: UserId", email AS "email: Email", name, role AS "role: Role"
               FROM sessions JOIN users ON users.id = user_id WHERE token_hash = ?"#,
            token_hash
        )
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::Unauthorized)?;
        Ok(Self { user, token_hash })
    }
}

pub async fn create(db: &SqlitePool, user_id: UserId) -> anyhow::Result<String> {
    let mut secret = [0; 32];
    getrandom::fill(&mut secret)?;
    let token = URL_SAFE_NO_PAD.encode(secret);
    let token_hash = hash(&token);
    sqlx::query!(
        "INSERT INTO sessions (token_hash, user_id) VALUES (?, ?)",
        token_hash,
        user_id
    )
    .execute(db)
    .await?;
    Ok(token)
}

fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(token).to_vec()
}
