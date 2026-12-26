use std::str::FromStr;
use std::sync::LazyLock;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{Error, PasswordHasher, PasswordVerifier};
use serde::Deserialize;
use sqlx::SqliteExecutor;
use tokio::task::spawn_blocking;
use utoipa::ToSchema;

use crate::language::Language;
use crate::users::{Email, Name, Role, User, UserId};

const MIN_LENGTH: usize = 10;

static NOBODY: LazyLock<Result<String, Error>> = LazyLock::new(|| hash("nobody"));

#[derive(Deserialize, ToSchema)]
#[serde(try_from = "String")]
pub struct NewPassword(String);

#[derive(Debug, thiserror::Error)]
#[error("a password needs at least {MIN_LENGTH} characters")]
pub struct TooShort;

impl FromStr for NewPassword {
    type Err = TooShort;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.chars().count() < MIN_LENGTH {
            return Err(TooShort);
        }
        Ok(Self(value.to_owned()))
    }
}

impl TryFrom<String> for NewPassword {
    type Error = TooShort;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl NewPassword {
    pub async fn hash(self) -> anyhow::Result<String> {
        Ok(spawn_blocking(move || hash(&self.0)).await??)
    }
}

pub async fn verify(password: String, hash: String) -> anyhow::Result<bool> {
    Ok(spawn_blocking(move || matches(&password, &hash)).await??)
}

pub async fn verify_nobody(password: String) -> anyhow::Result<()> {
    spawn_blocking(move || matches(&password, NOBODY.as_ref().map_err(Clone::clone)?)).await??;
    Ok(())
}

pub async fn store(
    db: impl SqliteExecutor<'_>,
    user_id: UserId,
    password_hash: String,
) -> sqlx::Result<User> {
    sqlx::query_as!(
        User,
        r#"UPDATE users SET password_hash = ? WHERE id = ?
           RETURNING id AS "id: UserId", email AS "email: Email", name AS "name: Name", role AS "role: Role", language AS "language: Language""#,
        password_hash,
        user_id
    )
    .fetch_one(db)
    .await
}

fn hash(password: &str) -> Result<String, Error> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

fn matches(password: &str, hash: &str) -> Result<bool, Error> {
    match Argon2::default().verify_password(password.as_bytes(), &PasswordHash::new(hash)?) {
        Ok(()) => Ok(true),
        Err(Error::PasswordInvalid) => Ok(false),
        Err(error) => Err(error),
    }
}
