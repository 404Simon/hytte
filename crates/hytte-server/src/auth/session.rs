use std::convert::Infallible;
use std::future::ready;

use axum::extract::FromRequestParts;
use axum::http::header::{AUTHORIZATION, COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName};
use sqlx::{SqliteExecutor, SqlitePool};
use utoipa::ToSchema;

use super::token::{self, Token};
use crate::app::AppState;
use crate::error::ApiError;
use crate::language::Language;
use crate::users::{Email, Name, Role, User, UserId};

const COOKIE_NAME: &str = "__Host-session";
const COOKIE_MAX_AGE: u32 = 400 * 24 * 60 * 60;

pub struct Session {
    pub user: User,
    pub token_hash: Vec<u8>,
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
            r#"SELECT EXISTS(SELECT 1 FROM active_sessions WHERE token_hash = ?) AS "exists: bool""#,
            self.token_hash
        )
        .fetch_one(db)
        .await
    }
}

impl FromRequestParts<AppState> for Session {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let secret = bearer_token(&parts.headers)
            .or_else(|| cookie_token(&parts.headers))
            .ok_or(ApiError::Unauthorized)?;
        let token_hash = token::hash(secret);
        let session = sqlx::query!(
            r#"SELECT id AS "id: UserId", email AS "email: Email", name AS "name: Name", role AS "role: Role", language AS "language: Language",
                      last_used_at <= unixepoch('now', '-1 day') AS "stale!: bool"
               FROM active_sessions JOIN users ON users.id = user_id WHERE token_hash = ?"#,
            token_hash
        )
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::Unauthorized)?;
        if session.stale {
            sqlx::query!(
                "UPDATE sessions SET last_used_at = unixepoch() WHERE token_hash = ?",
                token_hash
            )
            .execute(&state.db)
            .await?;
        }
        let user = User {
            id: session.id,
            email: session.email,
            name: session.name,
            role: session.role,
            language: session.language,
        };
        Ok(Self { user, token_hash })
    }
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

fn cookie_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|cookies| cookies.to_str().ok())
        .flat_map(|cookies| cookies.split("; "))
        .find_map(|cookie| cookie.strip_prefix(COOKIE_NAME)?.strip_prefix('='))
}

pub type SetCookie = [(HeaderName, String); 1];

pub fn cookie(token: &str) -> SetCookie {
    set_cookie(token, COOKIE_MAX_AGE)
}

pub fn expired_cookie() -> SetCookie {
    set_cookie("", 0)
}

fn set_cookie(token: &str, max_age: u32) -> SetCookie {
    let cookie = format!(
        "{COOKIE_NAME}={token}; Path=/; Max-Age={max_age}; Secure; HttpOnly; SameSite=Strict"
    );
    [(SET_COOKIE, cookie)]
}

#[derive(ToSchema)]
#[schema(rename_all = "lowercase")]
pub enum Delivery {
    Token,
    Cookie,
}

impl<S: Sync> FromRequestParts<S> for Delivery {
    type Rejection = Infallible;

    fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> impl Future<Output = Result<Self, Infallible>> {
        ready(Ok(match parts.headers.get("x-session") {
            Some(value) if value == "cookie" => Self::Cookie,
            _ => Self::Token,
        }))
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

pub async fn delete_expired(db: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM sessions WHERE token_hash NOT IN (SELECT token_hash FROM active_sessions)"
    )
    .execute(db)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn expired_sessions_are_deleted_with_their_push_devices() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO users (id, email, name, password_hash, role, language)
             VALUES (x'01', 'ada@example.org', 'Ada', '', 'admin', 'en');
             INSERT INTO sessions (token_hash, user_id, last_used_at) VALUES
               (x'02', x'01', unixepoch('now', '-89 days')),
               (x'03', x'01', unixepoch('now', '-90 days'));
             INSERT INTO push_devices (token_hash, endpoint, public_key, secret, zone) VALUES
               (x'02', 'https://push.example/kept', x'', x'', 'UTC'),
               (x'03', 'https://push.example/expired', x'', x'', 'UTC');",
        )
        .execute(&db)
        .await
        .unwrap();

        delete_expired(&db).await.unwrap();

        let left: Vec<Vec<u8>> = sqlx::query_scalar(
            "SELECT token_hash FROM sessions UNION ALL SELECT token_hash FROM push_devices",
        )
        .fetch_all(&db)
        .await
        .unwrap();
        assert_eq!(left, [[2], [2]]);
    }
}
