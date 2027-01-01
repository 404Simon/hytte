use std::collections::BTreeMap;
use std::future::ready;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::extract::{Form, FromRequestParts, Path, Query, State};
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use serde::Deserialize;
use serde_json::{Map, Value, json};

const SCOPES: &str = "openid email \
    https://www.googleapis.com/auth/calendar.calendarlist.readonly \
    https://www.googleapis.com/auth/calendar.events";
const PAGE: usize = 3;

type Fields = Map<String, Value>;

#[derive(Default)]
struct Calendar {
    events: BTreeMap<String, Stored>,
    version: usize,
    oldest: usize,
}

struct Stored {
    fields: Fields,
    version: usize,
}

#[derive(Default)]
struct World {
    calendars: BTreeMap<String, Calendar>,
    readonly: Vec<String>,
    expired: Vec<String>,
    broken: bool,
}

#[derive(Clone, Default)]
struct Shared(Arc<Mutex<World>>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, World> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Refusal(StatusCode, &'static str);

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let Self(status, reason) = self;
        let body =
            json!({ "error": { "code": status.as_u16(), "errors": [{ "reason": reason }] } });
        (status, Json(body)).into_response()
    }
}

struct Account(String);

impl FromRequestParts<Shared> for Account {
    type Rejection = Refusal;

    fn from_request_parts(
        parts: &mut Parts,
        world: &Shared,
    ) -> impl Future<Output = Result<Self, Refusal>> {
        let email = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok()?.strip_prefix("Bearer access:"));
        ready(match email {
            _ if world.lock().broken => {
                Err(Refusal(StatusCode::SERVICE_UNAVAILABLE, "backendError"))
            }
            Some(email) => Ok(Self(email.to_owned())),
            None => Err(Refusal(StatusCode::UNAUTHORIZED, "authError")),
        })
    }
}

pub fn router() -> Router {
    Router::new()
        .route("/login", get(login))
        .route("/token", post(token))
        .route("/revoke", post(expire))
        .route("/renew/{email}", post(renew))
        .route("/break", post(break_down))
        .route("/repair", post(repair))
        .route("/lock/{calendar}", post(lock))
        .route("/forget-changes/{calendar}", post(forget_changes))
        .route("/calendar/users/me/calendarList", get(list_calendars))
        .route(
            "/calendar/calendars/{calendar}/events",
            get(list_events).post(insert),
        )
        .route(
            "/calendar/calendars/{calendar}/events/{id}",
            patch(change).delete(remove).get(show),
        )
        .route(
            "/calendar/calendars/{calendar}/events/{id}/move",
            post(move_event),
        )
        .route(
            "/calendar/calendars/{calendar}/events/{id}/instances",
            get(instances),
        )
        .with_state(Shared::default())
}

#[derive(Deserialize)]
struct Login {
    redirect_uri: String,
    state: String,
    email: Option<String>,
}

async fn login(Query(login): Query<Login>) -> Response {
    let Login {
        redirect_uri,
        state,
        email,
    } = login;
    match email {
        Some(email) => {
            Redirect::to(&format!("{redirect_uri}?state={state}&code={email}")).into_response()
        }
        None => Html(format!(
            "<!doctype html><html lang=en><title>Google</title><main><h1>Google</h1><form>
             <input type=hidden name=redirect_uri value=\"{redirect_uri}\">
             <input type=hidden name=state value=\"{state}\">
             <label>Email <input name=email></label><button>Allow</button></form></main></html>"
        ))
        .into_response(),
    }
}

#[derive(Deserialize)]
struct TokenRequest {
    code: Option<String>,
    refresh_token: Option<String>,
}

async fn token(State(world): State<Shared>, Form(request): Form<TokenRequest>) -> Response {
    let email = request.code.or_else(|| {
        let token = request.refresh_token?;
        Some(token.strip_prefix("refresh:")?.to_owned())
    });
    let is_login = email.is_some();
    match email.filter(|email| is_login && !world.lock().expired.contains(email)) {
        None => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_grant" })),
        )
            .into_response(),
        Some(email) => {
            let scope = if email.starts_with("careless") {
                "openid email"
            } else {
                SCOPES
            };
            let identity = json!({ "sub": format!("id-{email}"), "email": email });
            Json(json!({
                "access_token": format!("access:{email}"),
                "expires_in": 3599,
                "refresh_token": format!("refresh:{email}"),
                "scope": scope,
                "id_token": format!("e30.{}.e30", URL_SAFE_NO_PAD.encode(identity.to_string())),
            }))
            .into_response()
        }
    }
}

#[derive(Deserialize)]
struct Revoked {
    token: String,
}

async fn expire(State(world): State<Shared>, Form(Revoked { token }): Form<Revoked>) {
    let email = token.trim_start_matches("refresh:").to_owned();
    world.lock().expired.push(email);
}

async fn renew(State(world): State<Shared>, Path(email): Path<String>) {
    world.lock().expired.retain(|expired| *expired != email);
}

async fn break_down(State(world): State<Shared>) {
    world.lock().broken = true;
}

async fn repair(State(world): State<Shared>) {
    world.lock().broken = false;
}

async fn lock(State(world): State<Shared>, Path(calendar): Path<String>) {
    world.lock().readonly.push(calendar);
}

async fn forget_changes(State(world): State<Shared>, Path(calendar): Path<String>) {
    let mut world = world.lock();
    let calendar = world.calendars.entry(calendar).or_default();
    calendar.oldest = calendar.version + 1;
    calendar.version += 1;
    calendar
        .events
        .retain(|_, event| event.fields.get("status") != Some(&json!("cancelled")));
}

async fn list_calendars(Account(email): Account) -> Json<Value> {
    Json(json!({ "items": [
        { "id": email, "summary": email, "summaryOverride": "Private", "backgroundColor": "#9fe1e7",
          "defaultReminders": [
            { "method": "popup", "minutes": 45 },
            { "method": "email", "minutes": 90 },
          ] },
        { "id": format!("team-{email}"), "summary": "Team", "backgroundColor": "#F83A22" },
        { "id": format!("holidays#{email}"), "summary": "Holidays" },
    ] }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListEvents {
    sync_token: Option<usize>,
    page_token: Option<usize>,
}

async fn list_events(
    Account(_): Account,
    State(world): State<Shared>,
    Path(name): Path<String>,
    Query(query): Query<ListEvents>,
) -> Result<Json<Value>, Refusal> {
    let mut world = world.lock();
    let readonly = world.readonly.contains(&name) || name.starts_with("holidays#");
    let calendar = world.calendars.entry(name).or_default();
    if query
        .sync_token
        .is_some_and(|token| token < calendar.oldest)
    {
        return Err(Refusal(StatusCode::GONE, "fullSyncRequired"));
    }
    let skipped = query.page_token.unwrap_or(0);
    let mut found: Vec<_> = calendar
        .events
        .values()
        .filter(|event| match query.sync_token {
            Some(token) => event.version > token,
            None => {
                event.fields.get("status") != Some(&json!("cancelled"))
                    || event.fields.contains_key("recurringEventId")
            }
        })
        .skip(skipped)
        .map(|event| &event.fields)
        .collect();
    let is_last = found.len() <= PAGE;
    found.truncate(PAGE);
    let mut page = json!({
        "timeZone": "Europe/Berlin",
        "accessRole": if readonly { "reader" } else { "owner" },
        "items": found,
    });
    let (name, token) = if is_last {
        ("nextSyncToken", calendar.version)
    } else {
        ("nextPageToken", skipped + PAGE)
    };
    if let Some(page) = page.as_object_mut() {
        page.insert(name.to_owned(), token.to_string().into());
    }
    Ok(Json(page))
}

fn save(calendar: &mut Calendar, id: &str, fields: Fields) {
    calendar.version += 1;
    let stored = Stored {
        fields,
        version: calendar.version,
    };
    calendar.events.insert(id.to_owned(), stored);
}

async fn insert(
    Account(email): Account,
    State(world): State<Shared>,
    Path(name): Path<String>,
    Json(mut fields): Json<Fields>,
) -> Result<Json<Value>, Refusal> {
    let mut world = world.lock();
    let calendar = world.calendars.entry(name).or_default();
    let id = fields
        .get("id")
        .and_then(Value::as_str)
        .map_or_else(|| format!("made{}", calendar.version), str::to_owned);
    if calendar.events.contains_key(&id) {
        return Err(Refusal(StatusCode::CONFLICT, "duplicate"));
    }
    let valid = |letter: char| letter.is_ascii_digit() || ('a'..='v').contains(&letter);
    if !id.chars().all(valid) {
        return Err(Refusal(StatusCode::BAD_REQUEST, "invalid"));
    }
    fields.retain(|_, value| !value.is_null());
    fields.insert("id".to_owned(), id.clone().into());
    fields.entry("status").or_insert_with(|| "confirmed".into());
    fields
        .entry("organizer")
        .or_insert_with(|| json!({ "email": email, "self": true }));
    normalize(&mut fields)?;
    save(calendar, &id, fields.clone());
    Ok(Json(fields.into()))
}

async fn show(
    Account(_): Account,
    State(world): State<Shared>,
    Path((name, id)): Path<(String, String)>,
) -> Result<Json<Value>, Refusal> {
    let mut world = world.lock();
    let calendar = world.calendars.entry(name).or_default();
    find(calendar, &id).map(|fields| Json(fields.into()))
}

async fn change(
    Account(_): Account,
    State(world): State<Shared>,
    Path((name, id)): Path<(String, String)>,
    Json(mut changes): Json<Fields>,
) -> Result<Json<Value>, Refusal> {
    let mut world = world.lock();
    if world.readonly.contains(&name) {
        return Err(Refusal(StatusCode::FORBIDDEN, "requiredAccessLevel"));
    }
    let calendar = world.calendars.entry(name).or_default();
    let mut fields = find(calendar, &id)?;
    if changes.remove("attendeesOmitted").is_some() {
        let answer = changes
            .remove("attendees")
            .and_then(|attendees| attendees.get(0).cloned())
            .unwrap_or_default();
        let attendee = fields
            .get_mut("attendees")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object_mut)
            .find(|attendee| attendee.get("email") == answer.get("email"))
            .ok_or(Refusal(StatusCode::FORBIDDEN, "forbidden"))?;
        let status = answer
            .get("responseStatus")
            .ok_or(Refusal(StatusCode::BAD_REQUEST, "invalid"))?;
        attendee.insert("responseStatus".to_owned(), status.clone());
    }
    let rescheduled = changes.contains_key("recurrence");
    for (name, value) in changes {
        if value.is_null() {
            fields.remove(&name);
        } else {
            fields.insert(name, value);
        }
    }
    normalize(&mut fields)?;
    if rescheduled {
        calendar
            .events
            .retain(|_, event| event.fields.get("recurringEventId") != Some(&json!(id)));
    }
    save(calendar, &id, fields.clone());
    Ok(Json(fields.into()))
}

async fn remove(
    Account(_): Account,
    State(world): State<Shared>,
    Path((name, id)): Path<(String, String)>,
) -> Result<StatusCode, Refusal> {
    let mut world = world.lock();
    if world.readonly.contains(&name) {
        return Err(Refusal(StatusCode::FORBIDDEN, "requiredAccessLevel"));
    }
    let calendar = world.calendars.entry(name).or_default();
    let mut fields = find(calendar, &id)?;
    if fields.get("status") == Some(&json!("cancelled")) {
        return Err(Refusal(StatusCode::GONE, "deleted"));
    }
    calendar
        .events
        .retain(|_, event| event.fields.get("recurringEventId") != Some(&json!(id)));
    fields.insert("status".to_owned(), "cancelled".into());
    save(calendar, &id, fields);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Move {
    destination: String,
}

async fn move_event(
    Account(_): Account,
    State(world): State<Shared>,
    Path((name, id)): Path<(String, String)>,
    Query(Move { destination }): Query<Move>,
) -> Result<Json<Value>, Refusal> {
    let mut world = world.lock();
    if world.readonly.contains(&destination) {
        return Err(Refusal(StatusCode::FORBIDDEN, "requiredAccessLevel"));
    }
    let calendar = world.calendars.entry(name).or_default();
    let fields = find(calendar, &id)?;
    let changed: Vec<_> = calendar
        .events
        .extract_if(.., |_, event| {
            event.fields.get("recurringEventId") == Some(&json!(id))
        })
        .collect();
    let mut cancelled = fields.clone();
    cancelled.insert("status".to_owned(), "cancelled".into());
    save(calendar, &id, cancelled);
    let calendar = world.calendars.entry(destination).or_default();
    save(calendar, &id, fields.clone());
    for (id, event) in changed {
        save(calendar, &id, event.fields);
    }
    Ok(Json(fields.into()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FindInstance {
    original_start: String,
}

async fn instances(
    Account(_): Account,
    State(world): State<Shared>,
    Path((name, id)): Path<(String, String)>,
    Query(FindInstance { original_start }): Query<FindInstance>,
) -> Result<Json<Value>, Refusal> {
    let mut world = world.lock();
    let calendar = world.calendars.entry(name).or_default();
    let compact: String = original_start
        .chars()
        .filter(|letter| !['-', ':'].contains(letter))
        .collect();
    let fields = find(calendar, &format!("{id}_{compact}"))?;
    Ok(Json(
        json!({ "timeZone": "Europe/Berlin", "items": [fields] }),
    ))
}

fn find(calendar: &Calendar, id: &str) -> Result<Fields, Refusal> {
    if let Some(event) = calendar.events.get(id) {
        return Ok(event.fields.clone());
    }
    instance(calendar, id).ok_or(Refusal(StatusCode::NOT_FOUND, "notFound"))
}

fn instance(calendar: &Calendar, id: &str) -> Option<Fields> {
    let (series, start) = id.rsplit_once('_')?;
    let mut fields = calendar.events.get(series)?.fields.clone();
    fields.remove("recurrence")?;
    let shifted = if start.contains('T') {
        let start = DateTime::strptime("%Y%m%dT%H%M%SZ", start).ok()?;
        let start = TimeZone::UTC.to_timestamp(start).ok()?;
        let time = |name: &str| -> Option<Timestamp> {
            fields.get(name)?.get("dateTime")?.as_str()?.parse().ok()
        };
        let end = start + time("end")?.duration_since(time("start")?);
        let zone = fields.get("start")?.get("timeZone").cloned();
        [start, end].map(|time| json!({ "dateTime": time.to_string(), "timeZone": zone }))
    } else {
        let start = jiff::civil::Date::strptime("%Y%m%d", start).ok()?;
        [start, start.tomorrow().ok()?].map(|day| json!({ "date": day.to_string() }))
    };
    let [start, end] = shifted;
    fields.insert("id".to_owned(), id.into());
    fields.insert("recurringEventId".to_owned(), series.into());
    fields.insert("originalStartTime".to_owned(), start.clone());
    fields.insert("start".to_owned(), start);
    fields.insert("end".to_owned(), end);
    Some(fields)
}

fn normalize(fields: &mut Fields) -> Result<(), Refusal> {
    let request = fields
        .get("conferenceData")
        .and_then(|data| data.get("createRequest"));
    if request.is_some() {
        let url = "https://meet.google.com/new";
        let entry_point = json!({ "entryPointType": "video", "uri": url });
        let conference = json!({ "entryPoints": [entry_point] });
        fields.insert("conferenceData".to_owned(), conference);
        fields.insert("hangoutLink".to_owned(), url.into());
    }
    let invalid = || Refusal(StatusCode::BAD_REQUEST, "invalid");
    for name in ["start", "end"] {
        let point = fields
            .get_mut(name)
            .and_then(Value::as_object_mut)
            .ok_or_else(invalid)?;
        point.retain(|_, value| !value.is_null());
        let Some(time) = point.get("dateTime").and_then(Value::as_str) else {
            if point.contains_key("date") {
                continue;
            }
            return Err(invalid());
        };
        if time.parse::<Timestamp>().is_ok() {
            continue;
        }
        let zone = point
            .get("timeZone")
            .and_then(Value::as_str)
            .ok_or_else(invalid)?;
        let time: DateTime = time.parse().ok().ok_or_else(invalid)?;
        let time = time.in_tz(zone).ok().ok_or_else(invalid)?.timestamp();
        point.insert("dateTime".to_owned(), time.to_string().into());
    }
    Ok(())
}
