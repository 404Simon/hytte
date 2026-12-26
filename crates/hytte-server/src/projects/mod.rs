pub mod invites;
mod members;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::session::{AdminSession, Session};
use crate::changes::Live;
use crate::error::ApiError;
use crate::users::{Name, Role, User, UserId};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, create))
        .routes(routes!(rename, remove))
        .routes(routes!(list_shared))
        .merge(invites::router())
        .merge(members::router())
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ToSchema, sqlx::Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct ProjectId(Uuid);

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Serialize, Deserialize, ToSchema, sqlx::Type,
)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum ProjectRole {
    Viewer,
    Editor,
    Owner,
}

#[derive(Serialize, ToSchema)]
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

#[derive(Serialize, ToSchema)]
struct Project {
    id: ProjectId,
    #[serde(flatten)]
    kind: ProjectKind,
    role: ProjectRole,
    revision: i64,
}

#[derive(Deserialize, ToSchema)]
struct ProjectDetails {
    name: Name,
}

#[utoipa::path(get, path = "/projects", responses((status = 200, body = Vec<Project>)))]
async fn list(
    session: Session,
    State(db): State<SqlitePool>,
) -> Result<Json<Vec<Project>>, ApiError> {
    let projects = sqlx::query_as!(
        Project,
        r#"SELECT id AS "id: ProjectId", name AS "kind: Name", role AS "role: ProjectRole",
                  revision
           FROM projects JOIN project_members ON project_id = id
           WHERE user_id = ? ORDER BY name COLLATE NOCASE, id"#,
        session.user.id
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(projects))
}

#[derive(Serialize, ToSchema)]
struct SharedProject {
    id: ProjectId,
    name: Name,
}

#[utoipa::path(get, path = "/admin/projects", responses((status = 200, body = Vec<SharedProject>)))]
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

#[utoipa::path(
    post,
    path = "/projects",
    request_body = ProjectDetails,
    responses((status = 201, body = Project)),
)]
async fn create(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Json(ProjectDetails { name }): Json<ProjectDetails>,
) -> Result<(StatusCode, Json<Project>), ApiError> {
    let mut tx = db.begin().await?;
    let id = insert_shared(&mut tx, session.user.id, &name).await?;
    tx.commit().await?;
    live.projects_changed([session.user.id]);
    let project = Project {
        id,
        kind: ProjectKind::Shared { name },
        role: ProjectRole::Owner,
        revision: 0,
    };
    Ok((StatusCode::CREATED, Json(project)))
}

#[utoipa::path(
    patch,
    path = "/projects/{id}",
    request_body = ProjectDetails,
    responses((status = 204)),
)]
async fn rename(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<ProjectId>,
    Json(ProjectDetails { name }): Json<ProjectDetails>,
) -> Result<StatusCode, ApiError> {
    require_manager(&db, id, &session.user).await?;
    sqlx::query!("UPDATE projects SET name = ? WHERE id = ?", name, id)
        .execute(&db)
        .await?;
    live.projects_changed(member_ids(&db, id).await?);
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/projects/{id}", responses((status = 204)))]
async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<ProjectId>,
) -> Result<StatusCode, ApiError> {
    require_manager(&db, id, &session.user).await?;
    let members = member_ids(&db, id).await?;
    sqlx::query!("DELETE FROM projects WHERE id = ?", id)
        .execute(&db)
        .await?;
    live.projects_changed(members);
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
    members::insert(db, id, owner, ProjectRole::Owner).await?;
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
    members::insert(db, id, user_id, ProjectRole::Owner).await
}

pub async fn repair_ownership(db: &mut SqliteConnection) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM projects WHERE id NOT IN (SELECT project_id FROM project_members)")
        .execute(&mut *db)
        .await?;
    members::replace_missing_owners(db).await
}

pub async fn require_role(
    db: impl SqliteExecutor<'_>,
    id: ProjectId,
    user: &User,
    minimum: ProjectRole,
) -> Result<(), ApiError> {
    match find_visible(db, id, user).await? {
        (_, Some(role)) if role >= minimum => Ok(()),
        _ => Err(ApiError::Forbidden),
    }
}

pub async fn is_member(
    db: impl SqliteExecutor<'_>,
    id: ProjectId,
    user_id: UserId,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS(
             SELECT 1 FROM project_members WHERE project_id = ? AND user_id = ?
           ) AS "exists: bool""#,
        id,
        user_id
    )
    .fetch_one(db)
    .await
}

pub async fn member_ids(db: impl SqliteExecutor<'_>, id: ProjectId) -> sqlx::Result<Vec<UserId>> {
    sqlx::query_scalar!(
        r#"SELECT user_id AS "user_id: UserId" FROM project_members WHERE project_id = ?"#,
        id
    )
    .fetch_all(db)
    .await
}

async fn require_manager(db: &SqlitePool, id: ProjectId, user: &User) -> Result<Name, ApiError> {
    match find_visible(db, id, user).await? {
        (ProjectKind::Personal, _) => Err(ApiError::Conflict),
        (ProjectKind::Shared { name }, Some(ProjectRole::Owner)) => Ok(name),
        (ProjectKind::Shared { name }, _) => match user.role {
            Role::Admin => Ok(name),
            Role::Member => Err(ApiError::Forbidden),
        },
    }
}

async fn find_visible(
    db: impl SqliteExecutor<'_>,
    id: ProjectId,
    user: &User,
) -> Result<(ProjectKind, Option<ProjectRole>), ApiError> {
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
    match (project.name.into(), project.role, user.role) {
        (ProjectKind::Personal, None, _) | (_, None, Role::Member) => Err(ApiError::NotFound),
        (kind, role, _) => Ok((kind, role)),
    }
}
