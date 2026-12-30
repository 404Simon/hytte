use std::sync::Arc;
use std::time::Instant;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool};
use uuid::Uuid;

use super::{ProjectId, ProjectRole, members, require_manager};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::limit::{Attempt, Limiter};
use crate::auth::session::Session;
use crate::auth::token::Token;
use crate::changes::Live;
use crate::error::ApiError;
use crate::invites;
use crate::language::Language;
use crate::mail::Mailer;
use crate::settings::Settings;
use crate::users::{Email, Name, Role, UserId};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, create))
        .routes(routes!(revoke))
        .routes(routes!(accept))
        .routes(routes!(decline))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct ProjectInviteId(Uuid);

#[derive(Serialize, ToSchema)]
struct ProjectInvite {
    id: ProjectInviteId,
    email: Email,
    role: ProjectRole,
}

#[derive(Serialize, ToSchema)]
struct CreatedProjectInvite {
    #[serde(flatten)]
    invite: ProjectInvite,
    #[serde(skip_serializing_if = "Option::is_none")]
    token: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReceivedInvite {
    id: ProjectInviteId,
    project_name: Name,
    role: ProjectRole,
    invited_by: Option<Name>,
}

#[derive(Deserialize, ToSchema)]
struct CreateProjectInvite {
    email: Email,
    role: ProjectRole,
}

#[utoipa::path(
    get,
    path = "/projects/{id}/invites",
    responses((status = 200, body = Vec<ProjectInvite>)),
)]
async fn list(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
) -> Result<Json<Vec<ProjectInvite>>, ApiError> {
    require_manager(&db, project_id, &session.user).await?;
    let invites = sqlx::query_as!(
        ProjectInvite,
        r#"SELECT project_invites.id AS "id: ProjectInviteId", project_invites.email AS "email: Email",
                  role AS "role: ProjectRole"
           FROM project_invites LEFT JOIN invites ON project_invite_id = project_invites.id
           WHERE project_id = ? AND (user_id IS NOT NULL OR expires_at > unixepoch())
           ORDER BY project_invites.id"#,
        project_id
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(invites))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/invites",
    request_body = CreateProjectInvite,
    responses((status = 201, body = CreatedProjectInvite)),
)]
async fn create(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    State(mailer): State<Option<Arc<Mailer>>>,
    State(limiter): State<Arc<Limiter>>,
    Path(project_id): Path<ProjectId>,
    Json(CreateProjectInvite { email, role }): Json<CreateProjectInvite>,
) -> Result<(StatusCode, Json<CreatedProjectInvite>), ApiError> {
    let project_name = require_manager(&db, project_id, &session.user).await?;
    invites::delete_expired(&db).await?;
    let recipient = sqlx::query!(
        r#"SELECT id AS "id: UserId", language AS "language: Language" FROM users WHERE email = ?"#,
        email
    )
    .fetch_optional(&db)
    .await?;
    let user_id = recipient.as_ref().map(|recipient| recipient.id);
    if user_id.is_none() && !may_invite_new_people(&db, session.user.role).await? {
        return Err(ApiError::Forbidden);
    }
    if is_member_or_invited(&db, project_id, user_id, &email).await? {
        return Err(ApiError::Conflict);
    }
    let token = match user_id {
        Some(_) => None,
        None => Some(Token::generate().map_err(anyhow::Error::from)?),
    };
    let secret = token.as_ref().map(|token| token.secret.clone());
    let is_admin = matches!(session.user.role, Role::Admin);
    let shares_link = mailer.is_none() || is_admin;
    if let Some(mailer) = mailer {
        let attempt = [Attempt::InviteEmail(session.user.id)];
        if !is_admin {
            limiter.count(&attempt, Instant::now())?;
        }
        mailer
            .send_project_invite(
                &email,
                &session.user.name,
                &project_name,
                secret.as_deref(),
                recipient.map_or(session.user.language, |recipient| recipient.language),
            )
            .await
            .inspect_err(|_| limiter.forgive(&attempt))
            .map_err(ApiError::MailFailed)?;
    }

    let id = ProjectInviteId(Uuid::now_v7());
    let mut tx = db.begin().await?;
    sqlx::query!(
        "INSERT INTO project_invites (id, project_id, email, role, invited_by, user_id)
         VALUES (?, ?, ?, ?, ?, ?)",
        id,
        project_id,
        email,
        role,
        session.user.id,
        user_id
    )
    .execute(&mut *tx)
    .await?;
    if let Some(token) = token {
        invites::insert(&mut tx, token, Some(&email), Some(id)).await?;
    }
    tx.commit().await?;
    if let Some(user_id) = user_id {
        live.inbox_changed(user_id);
    }
    live.project_changed(project_id);
    let created = CreatedProjectInvite {
        invite: ProjectInvite { id, email, role },
        token: secret.filter(|_| shares_link),
    };
    Ok((StatusCode::CREATED, Json(created)))
}

async fn may_invite_new_people(db: &SqlitePool, role: Role) -> sqlx::Result<bool> {
    match role {
        Role::Admin => Ok(true),
        Role::Member => Ok(Settings::load(db).await?.owners_invite_new_people),
    }
}

async fn is_member_or_invited(
    db: &SqlitePool,
    project_id: ProjectId,
    user_id: Option<UserId>,
    email: &Email,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM project_members WHERE project_id = ?1 AND user_id = ?2)
             OR EXISTS(SELECT 1 FROM project_invites
                       WHERE project_id = ?1 AND (user_id = ?2 OR email = ?3)) AS "exists: bool""#,
        project_id,
        user_id,
        email
    )
    .fetch_one(db)
    .await
}

#[utoipa::path(delete, path = "/projects/{id}/invites/{invite_id}", responses((status = 204)))]
async fn revoke(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((project_id, id)): Path<(ProjectId, ProjectInviteId)>,
) -> Result<StatusCode, ApiError> {
    require_manager(&db, project_id, &session.user).await?;
    let recipient = sqlx::query_scalar!(
        r#"DELETE FROM project_invites WHERE id = ? AND project_id = ?
           RETURNING user_id AS "user_id: UserId""#,
        id,
        project_id
    )
    .fetch_optional(&db)
    .await?
    .ok_or(ApiError::NotFound)?;
    if let Some(user_id) = recipient {
        live.inbox_changed(user_id);
    }
    live.project_changed(project_id);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn withdraw(
    db: impl SqliteExecutor<'_>,
    invited_by: UserId,
    project_id: Option<ProjectId>,
) -> sqlx::Result<Vec<UserId>> {
    let recipients = sqlx::query_scalar!(
        r#"DELETE FROM project_invites
           WHERE invited_by = ?1 AND (?2 IS NULL OR project_id = ?2)
           RETURNING user_id AS "user_id: UserId""#,
        invited_by,
        project_id
    )
    .fetch_all(db)
    .await?;
    Ok(recipients.into_iter().flatten().collect())
}

pub async fn received_by(
    db: impl SqliteExecutor<'_>,
    user_id: UserId,
) -> sqlx::Result<Vec<ReceivedInvite>> {
    sqlx::query_as!(
        ReceivedInvite,
        r#"SELECT project_invites.id AS "id: ProjectInviteId", projects.name AS "project_name!: Name",
                  project_invites.role AS "role: ProjectRole", inviter.name AS "invited_by?: Name"
           FROM project_invites
           JOIN projects ON projects.id = project_id
           LEFT JOIN users AS inviter ON inviter.id = invited_by
           WHERE user_id = ? ORDER BY project_invites.id"#,
        user_id
    )
    .fetch_all(db)
    .await
}

#[utoipa::path(post, path = "/project-invites/{id}/accept", responses((status = 204)))]
async fn accept(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<ProjectInviteId>,
) -> Result<StatusCode, ApiError> {
    let mut tx = db.begin().await?;
    let invite = sqlx::query!(
        r#"DELETE FROM project_invites WHERE id = ? AND user_id = ?
           RETURNING project_id AS "project_id: ProjectId", role AS "role: ProjectRole""#,
        id,
        session.user.id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    members::insert(&mut tx, invite.project_id, session.user.id, invite.role).await?;
    tx.commit().await?;
    live.inbox_changed(session.user.id);
    live.projects_changed([session.user.id]);
    live.project_changed(invite.project_id);
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/project-invites/{id}/decline", responses((status = 204)))]
async fn decline(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<ProjectInviteId>,
) -> Result<StatusCode, ApiError> {
    let project_id = sqlx::query_scalar!(
        r#"DELETE FROM project_invites WHERE id = ? AND user_id = ?
           RETURNING project_id AS "project_id: ProjectId""#,
        id,
        session.user.id
    )
    .fetch_optional(&db)
    .await?
    .ok_or(ApiError::NotFound)?;
    live.inbox_changed(session.user.id);
    live.project_changed(project_id);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn assign(
    db: &mut SqliteConnection,
    id: ProjectInviteId,
    user_id: UserId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE project_invites SET user_id = ? WHERE id = ?",
        user_id,
        id
    )
    .execute(db)
    .await?;
    Ok(())
}
