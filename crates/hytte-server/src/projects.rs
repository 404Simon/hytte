use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::session::{AdminSession, Session};
use crate::error::ApiError;
use crate::users::{Name, Role, User, UserId};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects", get(list).post(create))
        .route("/projects/{id}", patch(rename).delete(remove))
        .route("/admin/projects", get(list_shared))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct ProjectId(Uuid);

#[derive(Clone, Copy, Debug, Serialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
enum ProjectRole {
    Viewer,
    Editor,
    Owner,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum ProjectKind {
    Personal,
    Shared { name: Name },
}

impl From<Option<Name>> for ProjectKind {
    fn from(name: Option<Name>) -> Self {
        name.map_or(Self::Personal, |name| Self::Shared { name })
    }
}

#[derive(Serialize)]
struct Project {
    id: ProjectId,
    #[serde(flatten)]
    kind: ProjectKind,
    role: ProjectRole,
}

#[derive(Deserialize)]
struct ProjectDetails {
    name: Name,
}

async fn list(
    session: Session,
    State(db): State<SqlitePool>,
) -> Result<Json<Vec<Project>>, ApiError> {
    let projects = sqlx::query_as!(
        Project,
        r#"SELECT id AS "id: ProjectId", name AS "kind: Name", role AS "role: ProjectRole"
           FROM projects JOIN project_members ON project_id = id
           WHERE user_id = ? ORDER BY name COLLATE NOCASE, id"#,
        session.user.id
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(projects))
}

#[derive(Serialize)]
struct SharedProject {
    id: ProjectId,
    name: Name,
}

async fn list_shared(
    _: AdminSession,
    State(db): State<SqlitePool>,
) -> Result<Json<Vec<SharedProject>>, ApiError> {
    let projects = sqlx::query_as!(
        SharedProject,
        r#"SELECT id AS "id: ProjectId", name AS "name!: Name" FROM projects
           WHERE name IS NOT NULL ORDER BY name COLLATE NOCASE, id"#
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(projects))
}

async fn create(
    session: Session,
    State(db): State<SqlitePool>,
    Json(ProjectDetails { name }): Json<ProjectDetails>,
) -> Result<(StatusCode, Json<Project>), ApiError> {
    let mut tx = db.begin().await?;
    let id = insert_shared(&mut tx, session.user.id, &name).await?;
    tx.commit().await?;
    let project = Project {
        id,
        kind: ProjectKind::Shared { name },
        role: ProjectRole::Owner,
    };
    Ok((StatusCode::CREATED, Json(project)))
}

async fn rename(
    session: Session,
    State(db): State<SqlitePool>,
    Path(id): Path<ProjectId>,
    Json(ProjectDetails { name }): Json<ProjectDetails>,
) -> Result<StatusCode, ApiError> {
    require_manager(&db, id, &session.user).await?;
    sqlx::query!("UPDATE projects SET name = ? WHERE id = ?", name, id)
        .execute(&db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    Path(id): Path<ProjectId>,
) -> Result<StatusCode, ApiError> {
    require_manager(&db, id, &session.user).await?;
    sqlx::query!("DELETE FROM projects WHERE id = ?", id)
        .execute(&db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn insert_shared(
    db: &mut SqliteConnection,
    owner: UserId,
    name: &Name,
) -> sqlx::Result<ProjectId> {
    let id = ProjectId(Uuid::now_v7());
    sqlx::query!("INSERT INTO projects (id, name) VALUES (?, ?)", id, name)
        .execute(&mut *db)
        .await?;
    add_member(db, id, owner, ProjectRole::Owner).await?;
    Ok(id)
}

pub async fn insert_personal(db: &mut SqliteConnection, user_id: UserId) -> sqlx::Result<()> {
    let id = ProjectId(Uuid::now_v7());
    sqlx::query!(
        "INSERT INTO projects (id, personal_of) VALUES (?, ?)",
        id,
        user_id
    )
    .execute(&mut *db)
    .await?;
    add_member(db, id, user_id, ProjectRole::Owner).await
}

pub async fn delete_abandoned(db: &mut SqliteConnection) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM projects WHERE id NOT IN (SELECT project_id FROM project_members)")
        .execute(db)
        .await?;
    Ok(())
}

async fn add_member(
    db: &mut SqliteConnection,
    project_id: ProjectId,
    user_id: UserId,
    role: ProjectRole,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO project_members (project_id, user_id, role) VALUES (?, ?, ?)",
        project_id,
        user_id,
        role
    )
    .execute(db)
    .await?;
    Ok(())
}

async fn require_manager(db: &SqlitePool, id: ProjectId, user: &User) -> Result<(), ApiError> {
    let project = sqlx::query!(
        r#"SELECT name AS "name: Name", role AS "role?: ProjectRole"
           FROM projects LEFT JOIN project_members ON project_id = id AND user_id = ?
           WHERE id = ?"#,
        user.id,
        id
    )
    .fetch_optional(db)
    .await?
    .ok_or(ApiError::NotFound)?;
    match (ProjectKind::from(project.name), project.role, user.role) {
        (ProjectKind::Personal, Some(_), _) => Err(ApiError::Conflict),
        (ProjectKind::Shared { .. }, Some(ProjectRole::Owner), _)
        | (ProjectKind::Shared { .. }, _, Role::Admin) => Ok(()),
        (ProjectKind::Shared { .. }, Some(_), Role::Member) => Err(ApiError::Forbidden),
        (_, None, _) => Err(ApiError::NotFound),
    }
}
