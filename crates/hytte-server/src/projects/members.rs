use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool, SqliteTransaction};

use super::{ProjectId, ProjectRole, find_visible, require_manager};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::error::ApiError;
use crate::users::{Email, Name, UserId};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/members", get(list).post(add))
        .route(
            "/projects/{id}/members/{user_id}",
            patch(change_role).delete(remove),
        )
}

#[derive(Serialize)]
struct Member {
    id: UserId,
    email: Email,
    name: Name,
    role: ProjectRole,
}

#[derive(Deserialize)]
struct AddMember {
    email: Email,
    role: ProjectRole,
}

#[derive(Deserialize)]
struct ChangeRole {
    role: ProjectRole,
}

async fn list(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
) -> Result<Json<Vec<Member>>, ApiError> {
    find_visible(&db, project_id, &session.user).await?;
    let members = sqlx::query_as!(
        Member,
        r#"SELECT id AS "id: UserId", email AS "email: Email", name AS "name: Name",
                  project_members.role AS "role: ProjectRole"
           FROM project_members JOIN users ON id = user_id
           WHERE project_id = ? ORDER BY joined_at_ms, id"#,
        project_id
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(members))
}

async fn add(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
    Json(AddMember { email, role }): Json<AddMember>,
) -> Result<(StatusCode, Json<Member>), ApiError> {
    require_manager(&db, project_id, &session.user).await?;
    let user = sqlx::query!(
        r#"SELECT id AS "id: UserId", name AS "name: Name" FROM users WHERE email = ?"#,
        email
    )
    .fetch_optional(&db)
    .await?
    .ok_or(ApiError::UnknownEmail)?;
    let mut connection = db.acquire().await?;
    if !insert(&mut connection, project_id, user.id, role).await? {
        return Err(ApiError::Conflict);
    }
    let member = Member {
        id: user.id,
        email,
        name: user.name,
        role,
    };
    Ok((StatusCode::CREATED, Json(member)))
}

async fn change_role(
    session: Session,
    State(db): State<SqlitePool>,
    Path((project_id, user_id)): Path<(ProjectId, UserId)>,
    Json(ChangeRole { role }): Json<ChangeRole>,
) -> Result<StatusCode, ApiError> {
    require_manager(&db, project_id, &session.user).await?;
    let mut tx = db.begin().await?;
    let changed = sqlx::query!(
        "UPDATE project_members SET role = ? WHERE project_id = ? AND user_id = ?",
        role,
        project_id,
        user_id
    )
    .execute(&mut *tx)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    commit_with_owner(tx, project_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    Path((project_id, user_id)): Path<(ProjectId, UserId)>,
) -> Result<StatusCode, ApiError> {
    if user_id != session.user.id {
        require_manager(&db, project_id, &session.user).await?;
    }
    let mut tx = db.begin().await?;
    let removed = sqlx::query!(
        "DELETE FROM project_members WHERE project_id = ? AND user_id = ?",
        project_id,
        user_id
    )
    .execute(&mut *tx)
    .await?;
    if removed.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    commit_with_owner(tx, project_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn commit_with_owner(
    mut tx: SqliteTransaction<'_>,
    project_id: ProjectId,
) -> Result<(), ApiError> {
    let has_owner = sqlx::query_scalar!(
        r#"SELECT EXISTS(
             SELECT 1 FROM project_members WHERE project_id = ? AND role = 'owner'
           ) AS "exists: bool""#,
        project_id
    )
    .fetch_one(&mut *tx)
    .await?;
    if !has_owner {
        return Err(ApiError::Conflict);
    }
    tx.commit().await?;
    Ok(())
}

pub async fn insert(
    db: &mut SqliteConnection,
    project_id: ProjectId,
    user_id: UserId,
    role: ProjectRole,
) -> sqlx::Result<bool> {
    let inserted = sqlx::query!(
        "INSERT INTO project_members (project_id, user_id, role, joined_at_ms)
         VALUES (?, ?, ?, CAST(unixepoch('subsec') * 1000 AS INTEGER))
         ON CONFLICT DO NOTHING",
        project_id,
        user_id,
        role
    )
    .execute(db)
    .await?;
    Ok(inserted.rows_affected() == 1)
}

pub async fn replace_missing_owners(db: &mut SqliteConnection) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE project_members SET role = 'owner'
         WHERE (project_id, user_id) IN (
           SELECT project_id, user_id FROM (
             SELECT project_id, user_id, row_number() OVER (
               PARTITION BY project_id ORDER BY role = 'editor' DESC, joined_at_ms, user_id
             ) AS position
             FROM project_members
             WHERE project_id NOT IN (SELECT project_id FROM project_members WHERE role = 'owner')
           ) WHERE position = 1
         )"
    )
    .execute(db)
    .await?;
    Ok(())
}
