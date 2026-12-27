mod download;
mod refresh;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use hytte_core::Zone;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool, types};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use self::download::Address;
pub use self::download::Downloader;
pub use self::refresh::refresh_hourly;
use self::refresh::{Link, LoadError, fill, parse};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::{Access, CalendarId, Color, SubscriptionId};
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::projects::{ProjectId, ProjectRole, require_role};
use crate::users::{Name, UserId};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, create))
        .routes(routes!(replace, remove))
        .routes(routes!(link, unlink))
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Subscription {
    id: SubscriptionId,
    name: Name,
    color: Color,
    address: Address,
    loaded_at: i64,
    failed: bool,
    #[schema(value_type = Vec<LinkedProject>)]
    links: types::Json<Vec<LinkedProject>>,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all(serialize = "camelCase"))]
#[schema(rename_all = "camelCase")]
struct LinkedProject {
    project_id: ProjectId,
    access: Access,
}

#[derive(Deserialize, ToSchema)]
struct CreateSubscription {
    name: Name,
    color: Color,
    address: Address,
    zone: Zone,
}

#[derive(Deserialize, ToSchema)]
struct SubscriptionDetails {
    name: Name,
    color: Color,
}

#[derive(Deserialize, ToSchema)]
struct LinkDetails {
    access: Access,
}

impl From<LoadError> for ApiError {
    fn from(error: LoadError) -> Self {
        match error {
            LoadError::Download(error) => {
                tracing::warn!("load a calendar address: {error}");
                Self::AddressUnreachable
            }
            LoadError::NotACalendar(_) => Self::NotACalendar,
            LoadError::Internal(error) => Self::Internal(error),
        }
    }
}

#[utoipa::path(get, path = "/subscriptions", responses((status = 200, body = Vec<Subscription>)))]
async fn list(
    session: Session,
    State(db): State<SqlitePool>,
) -> Result<Json<Vec<Subscription>>, ApiError> {
    let subscriptions = sqlx::query_as!(
        Subscription,
        r#"SELECT id AS "id: SubscriptionId", name AS "name: Name", color AS "color: Color",
                  address AS "address: Address", loaded_at, failed AS "failed: bool",
                  (
                    SELECT json_group_array(json_object(
                      'project_id', lower(hex(project_id)), 'access', access
                    ))
                    FROM live_calendars WHERE subscription_id = subscriptions.id
                  ) AS "links!: types::Json<Vec<LinkedProject>>"
           FROM subscriptions WHERE user_id = ? ORDER BY name COLLATE NOCASE, id"#,
        session.user.id
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(subscriptions))
}

#[utoipa::path(
    post,
    path = "/subscriptions",
    request_body = CreateSubscription,
    responses((status = 204)),
)]
async fn create(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    State(downloader): State<Downloader>,
    Json(details): Json<CreateSubscription>,
) -> Result<StatusCode, ApiError> {
    let CreateSubscription {
        name,
        color,
        address,
        zone,
    } = details;
    let zone = String::from(zone);
    let content = downloader
        .download(&address)
        .await
        .map_err(LoadError::from)?;
    let events = parse(content.clone(), &zone).await?;
    let id = SubscriptionId(Uuid::now_v7());
    let mut tx = begin_write(&db).await?;
    sqlx::query!(
        "INSERT INTO subscriptions (id, user_id, name, color, address, zone, content)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        id,
        session.user.id,
        name,
        color,
        address,
        zone,
        content
    )
    .execute(&mut *tx)
    .await?;
    let project_id = sqlx::query_scalar!(
        r#"SELECT id AS "id: ProjectId" FROM projects WHERE personal_of = ?"#,
        session.user.id
    )
    .fetch_one(&mut *tx)
    .await?;
    let link = save_link(&mut tx, id, project_id, Access::Details).await?;
    let mut changes = fill(&mut tx, &link, &events).await?;
    changes.push(Change::updated(project_id, link.calendar_id));
    live.commit(tx, &changes).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/subscriptions/{id}",
    request_body = SubscriptionDetails,
    responses((status = 204)),
)]
async fn replace(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<SubscriptionId>,
    Json(SubscriptionDetails { name, color }): Json<SubscriptionDetails>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    require_subscription(&mut tx, id, session.user.id).await?;
    sqlx::query!(
        "UPDATE subscriptions SET name = ?, color = ? WHERE id = ?",
        name,
        color,
        id
    )
    .execute(&mut *tx)
    .await?;
    let changes: Vec<_> = sqlx::query!(
        r#"UPDATE calendars SET name = ?, color = ? WHERE subscription_id = ?
           RETURNING project_id AS "project_id: ProjectId", id AS "id: CalendarId",
                     deleted_at IS NOT NULL AS "deleted!: bool""#,
        name,
        color,
        id
    )
    .fetch_all(&mut *tx)
    .await?
    .into_iter()
    .filter(|calendar| !calendar.deleted)
    .map(|calendar| Change::updated(calendar.project_id, calendar.id))
    .collect();
    live.commit(tx, &changes).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/subscriptions/{id}", responses((status = 204)))]
async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<SubscriptionId>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    require_subscription(&mut tx, id, session.user.id).await?;
    let project_ids = sqlx::query_scalar!(
        r#"SELECT project_id AS "project_id: ProjectId" FROM calendars WHERE subscription_id = ?"#,
        id
    )
    .fetch_all(&mut *tx)
    .await?;
    sqlx::query!("DELETE FROM subscriptions WHERE id = ?", id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    for project_id in project_ids {
        live.project_changed(project_id);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/subscriptions/{id}/projects/{project_id}",
    request_body = LinkDetails,
    responses((status = 204)),
)]
async fn link(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, project_id)): Path<(SubscriptionId, ProjectId)>,
    Json(LinkDetails { access }): Json<LinkDetails>,
) -> Result<StatusCode, ApiError> {
    let subscription = sqlx::query!(
        "SELECT content, zone FROM subscriptions WHERE id = ? AND user_id = ?",
        id,
        session.user.id
    )
    .fetch_optional(&db)
    .await?
    .ok_or(ApiError::NotFound)?;
    let events = parse(subscription.content, &subscription.zone).await?;
    let mut tx = begin_write(&db).await?;
    require_subscription(&mut tx, id, session.user.id).await?;
    require_role(&mut *tx, project_id, &session.user, ProjectRole::Editor).await?;
    let link = save_link(&mut tx, id, project_id, access).await?;
    let mut changes = fill(&mut tx, &link, &events).await?;
    changes.push(Change::updated(project_id, link.calendar_id));
    live.commit(tx, &changes).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/subscriptions/{id}/projects/{project_id}",
    responses((status = 204)),
)]
async fn unlink(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((id, project_id)): Path<(SubscriptionId, ProjectId)>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    require_subscription(&mut tx, id, session.user.id).await?;
    let unlinked = sqlx::query!(
        "DELETE FROM calendars WHERE subscription_id = ? AND project_id = ?",
        id,
        project_id
    )
    .execute(&mut *tx)
    .await?;
    if unlinked.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    tx.commit().await?;
    live.project_changed(project_id);
    Ok(StatusCode::NO_CONTENT)
}

async fn require_subscription(
    db: &mut SqliteConnection,
    id: SubscriptionId,
    user_id: UserId,
) -> Result<(), ApiError> {
    sqlx::query_scalar!(
        "SELECT 1 FROM subscriptions WHERE id = ? AND user_id = ?",
        id,
        user_id
    )
    .fetch_optional(db)
    .await?
    .map(|_| ())
    .ok_or(ApiError::NotFound)
}

async fn save_link(
    db: &mut SqliteConnection,
    id: SubscriptionId,
    project_id: ProjectId,
    access: Access,
) -> sqlx::Result<Link> {
    sqlx::query!(
        "DELETE FROM calendars
         WHERE subscription_id = ? AND project_id = ? AND deleted_at IS NOT NULL",
        id,
        project_id
    )
    .execute(&mut *db)
    .await?;
    let new_id = CalendarId(Uuid::now_v7());
    let calendar_id = sqlx::query_scalar!(
        r#"INSERT INTO calendars (id, project_id, name, color, subscription_id, access)
           SELECT ?, ?, name, color, id, ? FROM subscriptions WHERE id = ?
           ON CONFLICT (project_id, subscription_id) DO UPDATE SET access = excluded.access
           RETURNING id AS "id: CalendarId""#,
        new_id,
        project_id,
        access,
        id
    )
    .fetch_one(db)
    .await?;
    Ok(Link {
        project_id,
        calendar_id,
        access,
    })
}
