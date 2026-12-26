use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use anyhow::Context;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use email_address::EmailAddress;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteExecutor, SqlitePool, SqliteTransaction};
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::password::NewPassword;
use crate::auth::session::AdminSession;
use crate::error::ApiError;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users", get(list).post(create))
        .route("/users/{id}", patch(change_role).delete(remove))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct UserId(Uuid);

#[derive(Clone, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Email(String);

impl Email {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Email {
    type Err = email_address::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let address = EmailAddress::from_str(value.trim())?;
        Ok(Self(address.email().to_lowercase()))
    }
}

impl TryFrom<String> for Email {
    type Error = email_address::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Name(String);

#[derive(Debug, thiserror::Error)]
#[error("a name needs 1 to {} printable characters", Name::MAX_LENGTH)]
pub struct InvalidName;

impl Display for Name {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Name {
    const MAX_LENGTH: usize = 100;
}

impl FromStr for Name {
    type Err = InvalidName;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let name = value.trim();
        if name.is_empty()
            || name.chars().count() > Self::MAX_LENGTH
            || name.contains(char::is_control)
        {
            return Err(InvalidName);
        }
        Ok(Self(name.to_owned()))
    }
}

impl TryFrom<String> for Name {
    type Error = InvalidName;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Member,
}

#[derive(Serialize)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub name: Name,
    pub role: Role,
}

pub struct FirstAdmin {
    pub email: Email,
    pub password: NewPassword,
}

pub async fn ensure_admin(db: &SqlitePool, admin: Option<FirstAdmin>) -> anyhow::Result<()> {
    let has_users = sqlx::query_scalar!(r#"SELECT EXISTS(SELECT 1 FROM users) AS "exists: bool""#)
        .fetch_one(db)
        .await?;
    if has_users {
        return Ok(());
    }
    let FirstAdmin { email, password } =
        admin.context("the first start needs HYTTE_ADMIN_EMAIL and HYTTE_ADMIN_PASSWORD")?;
    let name = email.0.split('@').next().unwrap_or_default().parse()?;
    insert(db, email, name, password.hash().await?, Role::Admin).await?;
    Ok(())
}

pub async fn exists(db: &SqlitePool, email: &Email) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM users WHERE email = ?) AS "exists: bool""#,
        email
    )
    .fetch_one(db)
    .await
}

pub async fn insert(
    db: impl SqliteExecutor<'_>,
    email: Email,
    name: Name,
    password_hash: String,
    role: Role,
) -> Result<User, InsertError> {
    let id = UserId(Uuid::now_v7());
    sqlx::query!(
        "INSERT INTO users (id, email, name, password_hash, role) VALUES (?, ?, ?, ?, ?)",
        id,
        email,
        name,
        password_hash,
        role
    )
    .execute(db)
    .await?;
    Ok(User {
        id,
        email,
        name,
        role,
    })
}

#[derive(Debug, thiserror::Error)]
pub enum InsertError {
    #[error("the email address already has an account")]
    EmailTaken,
    #[error(transparent)]
    Database(sqlx::Error),
}

impl From<sqlx::Error> for InsertError {
    fn from(error: sqlx::Error) -> Self {
        match error.as_database_error() {
            Some(cause) if cause.is_unique_violation() => Self::EmailTaken,
            _ => Self::Database(error),
        }
    }
}

#[derive(Deserialize)]
struct CreateUser {
    email: Email,
    name: Name,
    password: NewPassword,
}

async fn list(_: AdminSession, State(db): State<SqlitePool>) -> Result<Json<Vec<User>>, ApiError> {
    let users = sqlx::query_as!(
        User,
        r#"SELECT id AS "id: UserId", email AS "email: Email", name AS "name: Name", role AS "role: Role"
           FROM users ORDER BY name COLLATE NOCASE, email"#
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(users))
}

async fn create(
    _: AdminSession,
    State(db): State<SqlitePool>,
    Json(request): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let password_hash = request.password.hash().await?;
    let user = insert(
        &db,
        request.email,
        request.name,
        password_hash,
        Role::Member,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(user)))
}

#[derive(Deserialize)]
struct ChangeRole {
    role: Role,
}

async fn change_role(
    _: AdminSession,
    State(db): State<SqlitePool>,
    Path(id): Path<UserId>,
    Json(request): Json<ChangeRole>,
) -> Result<StatusCode, ApiError> {
    let mut tx = db.begin().await?;
    let changed = sqlx::query!("UPDATE users SET role = ? WHERE id = ?", request.role, id)
        .execute(&mut *tx)
        .await?;
    if changed.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    commit_with_admin(tx).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(
    _: AdminSession,
    State(db): State<SqlitePool>,
    Path(id): Path<UserId>,
) -> Result<StatusCode, ApiError> {
    let mut tx = db.begin().await?;
    let removed = sqlx::query!("DELETE FROM users WHERE id = ?", id)
        .execute(&mut *tx)
        .await?;
    if removed.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    commit_with_admin(tx).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn commit_with_admin(mut tx: SqliteTransaction<'_>) -> Result<(), ApiError> {
    let has_admin = sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM users WHERE role = 'admin') AS "exists: bool""#
    )
    .fetch_one(&mut *tx)
    .await?;
    if !has_admin {
        return Err(ApiError::Conflict);
    }
    tx.commit().await?;
    Ok(())
}
