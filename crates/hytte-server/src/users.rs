use std::str::FromStr;

use anyhow::Context;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use email_address::EmailAddress;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool, SqliteTransaction};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::password::NewPassword;
use crate::auth::session::AdminSession;
use crate::changes::Live;
use crate::error::ApiError;
use crate::language::Language;
use crate::projects;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, create))
        .routes(routes!(change_role, remove))
}

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    ToSchema,
    sqlx::Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct UserId(Uuid);

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema, sqlx::Type,
)]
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

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Name(String);

#[derive(Debug, thiserror::Error)]
#[error("a name needs 1 to {} printable characters", Name::MAX_LENGTH)]
pub struct InvalidName;

impl Name {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn shortened(text: &str) -> Result<Self, InvalidName> {
        let name: String = text
            .chars()
            .filter(|letter| !letter.is_control())
            .take(Self::MAX_LENGTH)
            .collect();
        name.parse()
    }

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

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Member,
}

#[derive(Serialize, ToSchema)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub name: Name,
    pub role: Role,
    pub language: Language,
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
    let password_hash = password.hash().await?;
    let mut tx = db.begin().await?;
    insert(
        &mut tx,
        email,
        name,
        password_hash,
        Role::Admin,
        Language::En,
    )
    .await?;
    tx.commit().await?;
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
    db: &mut SqliteConnection,
    email: Email,
    name: Name,
    password_hash: String,
    role: Role,
    language: Language,
) -> Result<User, InsertError> {
    let id = UserId(Uuid::now_v7());
    sqlx::query!(
        "INSERT INTO users (id, email, name, password_hash, role, language) VALUES (?, ?, ?, ?, ?, ?)",
        id,
        email,
        name,
        password_hash,
        role,
        language
    )
    .execute(&mut *db)
    .await?;
    projects::insert_personal(db, id).await?;
    Ok(User {
        id,
        email,
        name,
        role,
        language,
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

#[derive(Deserialize, ToSchema)]
struct CreateUser {
    email: Email,
    name: Name,
    password: NewPassword,
}

#[utoipa::path(get, path = "/users", responses((status = 200, body = Vec<User>)))]
async fn list(_: AdminSession, State(db): State<SqlitePool>) -> Result<Json<Vec<User>>, ApiError> {
    let users = sqlx::query_as!(
        User,
        r#"SELECT id AS "id: UserId", email AS "email: Email", name AS "name: Name", role AS "role: Role", language AS "language: Language"
           FROM users ORDER BY name COLLATE NOCASE, email"#
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(users))
}

#[utoipa::path(
    post,
    path = "/users",
    request_body = CreateUser,
    responses((status = 201, body = User)),
)]
async fn create(
    AdminSession(admin): AdminSession,
    State(db): State<SqlitePool>,
    Json(request): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let password_hash = request.password.hash().await?;
    let mut tx = db.begin().await?;
    let user = insert(
        &mut tx,
        request.email,
        request.name,
        password_hash,
        Role::Member,
        admin.language,
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(user)))
}

#[derive(Deserialize, ToSchema)]
struct ChangeRole {
    role: Role,
}

#[utoipa::path(patch, path = "/users/{id}", request_body = ChangeRole, responses((status = 204)))]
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

#[utoipa::path(delete, path = "/users/{id}", responses((status = 204)))]
async fn remove(
    _: AdminSession,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<UserId>,
) -> Result<StatusCode, ApiError> {
    live.inboxes_changed(delete(&db, id).await?);
    Ok(StatusCode::NO_CONTENT)
}

async fn delete(db: &SqlitePool, id: UserId) -> Result<Vec<UserId>, ApiError> {
    let mut tx = db.begin().await?;
    let uninvited = projects::invites::withdraw(&mut *tx, id, None).await?;
    let removed = sqlx::query!("DELETE FROM users WHERE id = ?", id)
        .execute(&mut *tx)
        .await?;
    if removed.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    projects::repair_ownership(&mut tx).await?;
    commit_with_admin(tx).await?;
    Ok(uninvited)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn removing_a_user_deletes_the_projects_nobody_else_is_in() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        let mut ids = Vec::new();
        for (email, role) in [
            ("ada@example.org", Role::Admin),
            ("bob@example.org", Role::Member),
        ] {
            let mut tx = db.begin().await.unwrap();
            let user = insert(
                &mut tx,
                email.parse().unwrap(),
                "A".parse().unwrap(),
                String::new(),
                role,
                Language::En,
            )
            .await
            .unwrap();
            projects::insert_shared(&mut tx, user.id, &"Band".parse().unwrap())
                .await
                .unwrap();
            tx.commit().await.unwrap();
            ids.push(user.id);
        }

        delete(&db, ids[1]).await.ok().unwrap();

        let projects: i64 = sqlx::query_scalar("SELECT count(*) FROM projects")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(projects, 2);
    }
}
