use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::password::NewPassword;
use crate::auth::session::{AdminSession, Delivery, Session};
use crate::auth::token::{self, Token};
use crate::auth::{self, LoginResponse, StartedSession};
use crate::changes::Live;
use crate::client_network::ClientNetwork;
use crate::error::ApiError;
use crate::language::Language;
use crate::mail::Mailer;
use crate::projects::{self, ProjectId, invites::ProjectInviteId};
use crate::users::{self, Email, Name, Role, User};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, create))
        .routes(routes!(revoke))
        .routes(routes!(accept))
        .routes(routes!(claim))
        .routes(routes!(lookup))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
struct InviteId(Uuid);

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Invite {
    id: InviteId,
    email: Option<Email>,
    expires_at: i64,
}

#[derive(Serialize, ToSchema)]
pub struct CreatedInvite {
    token: String,
    #[serde(flatten)]
    invite: Invite,
}

#[derive(Deserialize, ToSchema)]
struct CreateInvite {
    email: Option<Email>,
}

#[derive(Deserialize, ToSchema)]
struct AcceptInvite {
    token: String,
    email: Email,
    name: Name,
    password: NewPassword,
    language: Language,
}

#[utoipa::path(get, path = "/invites", responses((status = 200, body = Vec<Invite>)))]
async fn list(
    _: AdminSession,
    State(db): State<SqlitePool>,
) -> Result<Json<Vec<Invite>>, ApiError> {
    let invites = sqlx::query_as!(
        Invite,
        r#"SELECT id AS "id: InviteId", email AS "email: Email", expires_at FROM invites
           WHERE expires_at > unixepoch() ORDER BY expires_at"#
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(invites))
}

#[utoipa::path(
    post,
    path = "/invites",
    request_body = CreateInvite,
    responses((status = 201, body = CreatedInvite)),
)]
async fn create(
    AdminSession(admin): AdminSession,
    State(db): State<SqlitePool>,
    State(mailer): State<Option<Arc<Mailer>>>,
    Json(CreateInvite { email }): Json<CreateInvite>,
) -> Result<(StatusCode, Json<CreatedInvite>), ApiError> {
    let token = Token::generate().map_err(anyhow::Error::from)?;
    if let Some(email) = &email {
        let mailer = mailer.ok_or(ApiError::MailDisabled)?;
        if users::exists(&db, email).await? {
            return Err(ApiError::Conflict);
        }
        mailer
            .send_invite(email, &admin.name, &token.secret, admin.language)
            .await
            .map_err(ApiError::MailFailed)?;
    }
    let mut connection = db.acquire().await?;
    let invite = insert(&mut connection, token, email.as_ref(), None).await?;
    Ok((StatusCode::CREATED, Json(invite)))
}

#[utoipa::path(delete, path = "/invites/{id}", responses((status = 204)))]
async fn revoke(
    _: AdminSession,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<InviteId>,
) -> Result<StatusCode, ApiError> {
    let mut tx = db.begin().await?;
    let invite = sqlx::query!(
        r#"DELETE FROM invites WHERE id = ?
           RETURNING project_invite_id AS "project_invite_id: ProjectInviteId""#,
        id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    let project_id = sqlx::query_scalar!(
        r#"DELETE FROM project_invites WHERE id = ? RETURNING project_id AS "project_id: ProjectId""#,
        invite.project_invite_id
    )
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    if let Some(project_id) = project_id {
        live.project_changed(project_id);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
struct InviteToken {
    token: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct InviteDetails {
    email: Option<Email>,
    project_name: Option<Name>,
    invited_by: Option<Name>,
}

#[utoipa::path(
    post,
    path = "/invites/lookup",
    request_body = InviteToken,
    responses((status = 200, body = InviteDetails)),
)]
async fn lookup(
    State(db): State<SqlitePool>,
    Json(request): Json<InviteToken>,
) -> Result<Json<InviteDetails>, ApiError> {
    let token_hash = token::hash(&request.token);
    let details = sqlx::query_as!(
        InviteDetails,
        r#"SELECT invites.email AS "email: Email", projects.name AS "project_name?: Name",
                  inviter.name AS "invited_by?: Name"
           FROM invites
           LEFT JOIN project_invites ON project_invites.id = project_invite_id
           LEFT JOIN projects ON projects.id = project_id
           LEFT JOIN users AS inviter ON inviter.id = invited_by
           WHERE token_hash = ? AND expires_at > unixepoch()"#,
        token_hash
    )
    .fetch_optional(&db)
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(Json(details))
}

#[utoipa::path(
    post,
    path = "/invites/claim",
    request_body = InviteToken,
    responses((status = 204)),
)]
async fn claim(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Json(request): Json<InviteToken>,
) -> Result<StatusCode, ApiError> {
    let token_hash = token::hash(&request.token);
    let mut tx = db.begin().await?;
    let project_invite_id = sqlx::query_scalar!(
        r#"DELETE FROM invites
           WHERE token_hash = ? AND expires_at > unixepoch() AND project_invite_id IS NOT NULL
           RETURNING project_invite_id AS "id!: ProjectInviteId""#,
        token_hash
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    projects::invites::assign(&mut tx, project_invite_id, session.user.id).await?;
    tx.commit().await?;
    live.inbox_changed(session.user.id);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_expired(db: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM project_invites
         WHERE id IN (SELECT project_invite_id FROM invites WHERE expires_at <= unixepoch())"
    )
    .execute(db)
    .await?;
    sqlx::query!("DELETE FROM invites WHERE expires_at <= unixepoch()")
        .execute(db)
        .await?;
    Ok(())
}

#[utoipa::path(
    post,
    path = "/invites/accept", params(("x-session" = inline(Option<Delivery>), Header)),
    request_body = AcceptInvite,
    responses((status = 201, body = LoginResponse)),
)]
async fn accept(
    State(db): State<SqlitePool>,
    ClientNetwork(network): ClientNetwork,
    delivery: Delivery,
    Json(request): Json<AcceptInvite>,
) -> Result<(StatusCode, StartedSession), ApiError> {
    let user = redeem(&db, request).await?;
    let session = auth::start_session(&db, user, network, delivery).await?;
    Ok((StatusCode::CREATED, session))
}

pub async fn insert(
    db: &mut SqliteConnection,
    token: Token,
    email: Option<&Email>,
    project_invite_id: Option<ProjectInviteId>,
) -> sqlx::Result<CreatedInvite> {
    let id = InviteId(Uuid::now_v7());
    let expires_at = sqlx::query_scalar!(
        r#"INSERT INTO invites (id, token_hash, email, project_invite_id, expires_at)
           VALUES (?, ?, ?, ?, unixepoch('now', '+7 days')) RETURNING expires_at"#,
        id,
        token.hash,
        email,
        project_invite_id
    )
    .fetch_one(db)
    .await?;
    Ok(CreatedInvite {
        token: token.secret,
        invite: Invite {
            id,
            email: email.cloned(),
            expires_at,
        },
    })
}

async fn redeem(db: &SqlitePool, request: AcceptInvite) -> Result<User, ApiError> {
    let token_hash = token::hash(&request.token);
    let valid = sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM invites WHERE token_hash = ? AND expires_at > unixepoch())
           AS "exists: bool""#,
        token_hash
    )
    .fetch_one(db)
    .await?;
    if !valid {
        return Err(ApiError::NotFound);
    }
    let password_hash = request.password.hash().await?;
    let mut tx = db.begin().await?;
    let invite = sqlx::query!(
        r#"DELETE FROM invites WHERE token_hash = ?
           RETURNING email AS "email: Email",
                     project_invite_id AS "project_invite_id: ProjectInviteId""#,
        token_hash
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    if invite.email.is_some_and(|email| email != request.email) {
        return Err(ApiError::Forbidden);
    }
    let user = users::insert(
        &mut tx,
        request.email,
        request.name,
        password_hash,
        Role::Member,
        request.language,
    )
    .await?;
    if let Some(id) = invite.project_invite_id {
        projects::invites::assign(&mut tx, id, user.id).await?;
    }
    tx.commit().await?;
    Ok(user)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn expired_invites_cannot_be_used() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        let accept = |invite: CreatedInvite| AcceptInvite {
            token: invite.token,
            email: "bob@example.org".parse().unwrap(),
            name: "Bob".parse().unwrap(),
            password: "correct horse".parse().unwrap(),
            language: Language::En,
        };

        let issue = async || {
            let mut connection = db.acquire().await.unwrap();
            insert(&mut connection, Token::generate().unwrap(), None, None).await
        };

        let expired = issue().await.unwrap();
        sqlx::raw_sql("UPDATE invites SET expires_at = unixepoch()")
            .execute(&db)
            .await
            .unwrap();
        let fresh = issue().await.unwrap();

        assert!(matches!(
            redeem(&db, accept(expired)).await,
            Err(ApiError::NotFound)
        ));
        assert!(redeem(&db, accept(fresh)).await.is_ok());
    }

    #[tokio::test]
    async fn expired_project_invites_make_room_for_new_ones() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO projects (id, name) VALUES (x'01', 'Band');
             INSERT INTO project_invites (id, project_id, email, role)
             VALUES (x'02', x'01', 'old@example.org', 'viewer'), (x'03', x'01', 'new@example.org', 'viewer');
             INSERT INTO invites (id, token_hash, project_invite_id, expires_at)
             VALUES (x'04', x'04', x'02', unixepoch()), (x'05', x'05', x'03', unixepoch() + 60);",
        )
        .execute(&db)
        .await
        .unwrap();

        delete_expired(&db).await.unwrap();

        let left: Vec<String> = sqlx::query_scalar("SELECT email FROM project_invites")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(left, ["new@example.org"]);
    }
}
