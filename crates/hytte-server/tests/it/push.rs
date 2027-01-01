use std::net::TcpListener;
use std::sync::{Arc, LazyLock, Mutex};
use std::thread;
use std::time::Duration;

use aws_lc_rs::aead::{AES_128_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use aws_lc_rs::agreement::{ECDH_P256, PrivateKey, UnparsedPublicKey, agree};
use aws_lc_rs::hkdf::{HKDF_SHA256, KeyType, Prk, Salt};
use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::routing::post;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use http::HeaderMap;
use jiff::{Timestamp, ToSpan};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::band::{Band, eventually};
use crate::event_people::chosen;
use crate::events::Event;
use crate::server::PASSWORD;

const SECRET: &[u8; 16] = b"a shared example";

static RECEIVER: LazyLock<PrivateKey> = LazyLock::new(|| PrivateKey::generate(&ECDH_P256).unwrap());

struct Message {
    device: String,
    headers: HeaderMap,
    content: Value,
}

type Messages = Arc<Mutex<Vec<Message>>>;

struct PushService {
    url: String,
    messages: Messages,
}

impl PushService {
    fn open() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let messages = Messages::default();
        let router = Router::new()
            .route("/{status}/{device}", post(receive))
            .with_state(Arc::clone(&messages));
        thread::spawn(|| {
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                axum::serve(listener, router).await.unwrap();
            });
        });
        Self { url, messages }
    }

    fn titles(&self, device: &str) -> Vec<String> {
        let messages = self.messages.lock().unwrap();
        let mut titles: Vec<_> = messages
            .iter()
            .filter(|message| message.device == device)
            .map(|message| message.content["title"].as_str().unwrap().to_owned())
            .collect();
        titles.sort();
        titles
    }
}

async fn receive(
    State(messages): State<Messages>,
    Path((status, device)): Path<(u16, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    messages.lock().unwrap().push(Message {
        device,
        headers,
        content: serde_json::from_slice(&decrypt(&body)).unwrap(),
    });
    StatusCode::from_u16(status).unwrap()
}

struct Length(usize);

impl KeyType for Length {
    fn len(&self) -> usize {
        self.0
    }
}

fn public_key() -> Vec<u8> {
    RECEIVER.compute_public_key().unwrap().as_ref().to_vec()
}

fn derive<const N: usize>(key: &Prk, info: &[u8]) -> [u8; N] {
    let mut derived = [0; N];
    let info = [info];
    key.expand(&info, Length(N))
        .unwrap()
        .fill(&mut derived)
        .unwrap();
    derived
}

fn decrypt(message: &[u8]) -> Vec<u8> {
    let (salt, rest) = message.split_at(16);
    let (sender, sealed) = rest[5..].split_at(rest[4].into());
    let info = [b"WebPush: info\0", public_key().as_slice(), sender].concat();
    let sender = UnparsedPublicKey::new(&ECDH_P256, sender);
    let shared: [u8; 32] = agree(&RECEIVER, sender, (), |shared| {
        let key = Salt::new(HKDF_SHA256, SECRET).extract(shared);
        Ok(derive(&key, &info))
    })
    .unwrap();
    let key = Salt::new(HKDF_SHA256, salt).extract(&shared);
    let content_key: [u8; 16] = derive(&key, b"Content-Encoding: aes128gcm\0");
    let nonce = Nonce::assume_unique_for_key(derive(&key, b"Content-Encoding: nonce\0"));
    let mut content = sealed.to_vec();
    let content = LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &content_key).unwrap())
        .open_in_place(nonce, Aad::empty(), &mut content)
        .unwrap();
    content.strip_suffix(&[2]).unwrap().to_vec()
}

impl Band {
    fn register(&self, token: &str, endpoint: &str) -> StatusCode {
        let device = json!({
            "endpoint": endpoint,
            "keys": { "p256dh": URL_SAFE_NO_PAD.encode(public_key()), "auth": URL_SAFE_NO_PAD.encode(SECRET) },
            "zone": "Europe/Berlin",
        });
        self.send(Method::PUT, "/push/device", token, &device)
            .status()
    }

    fn reminded_calendar(&self, tokens: &[&String]) -> String {
        let calendar = self.calendar(&self.path, "Gigs");
        let path = format!("{}/calendars/{calendar}/preferences", self.path);
        let preferences = json!({ "color": null, "reminders": { "timed": [60], "allDay": [] } });
        for token in tokens {
            let saved = self.send(Method::PUT, &path, token, &preferences);
            assert_eq!(saved.status(), StatusCode::NO_CONTENT);
        }
        calendar
    }

    fn pass_a_second(&mut self) {
        thread::sleep(Duration::from_millis(2100));
        self.restart();
    }
}

fn start() -> Timestamp {
    Timestamp::from_second((Timestamp::now() + 1.hour() + 1.second()).as_second()).unwrap()
}

fn in_an_hour() -> Value {
    let moment = |time: Timestamp| {
        let local = time.strftime("%Y-%m-%dT%H:%M:%S").to_string();
        json!({ "local": local, "zone": "UTC" })
    };
    let start = start();
    json!({ "span": { "kind": "timed", "start": moment(start), "end": moment(start + 1.hour()) } })
}

#[test]
fn a_reminder_reaches_the_device_once() {
    let service = PushService::open();
    let mut band = Band::new();
    let owner = band.owner.clone();
    let key: Value = band.get("/push/key", &owner);
    let endpoint = format!("{}/201/phone", service.url);
    assert_eq!(band.register(&owner, &endpoint), StatusCode::NO_CONTENT);
    let calendar = band.reminded_calendar(&[&owner]);
    let event = Event::new_id();
    let schedule = in_an_hour();
    let body = json!({
        "id": event.id, "calendarId": calendar, "title": "Gig", "location": "Club",
        "schedule": schedule,
    });
    assert_eq!(band.create_event(&owner, &body), StatusCode::CREATED);

    band.pass_a_second();
    eventually(|| service.titles("phone") == ["Gig"]);
    let start = schedule["span"]["start"]["local"].as_str().unwrap();
    let (day, _) = start.split_once('T').unwrap();
    {
        let messages = service.messages.lock().unwrap();
        let Message {
            headers, content, ..
        } = &messages[0];
        assert_eq!(
            *content,
            json!({
                "id": format!("{}_{day}", event.id),
                "title": "Gig",
                "location": "Club",
                "start": format!("{start}Z"),
                "allDay": false,
                "language": "en",
            })
        );
        assert_eq!(headers["content-encoding"], "aes128gcm");
        let authorization = headers["authorization"].to_str().unwrap();
        assert!(authorization.ends_with(&format!(", k={}", key["key"].as_str().unwrap())));
        let ttl: u64 = headers["ttl"].to_str().unwrap().parse().unwrap();
        assert!((3500..=3600).contains(&ttl));
    }

    band.event(&calendar, "", &in_an_hour());
    band.pass_a_second();
    eventually(|| service.titles("phone").len() > 1);
    assert_eq!(service.titles("phone"), ["Gig", "Untitled"]);
}

#[test]
fn nobody_is_reminded_of_events_they_skip() {
    let service = PushService::open();
    let mut band = Band::new();
    let viewer = band.member("viewer");
    let owner = band.owner.clone();
    band.register(&viewer, &format!("{}/201/phone", service.url));
    let calendar = band.reminded_calendar(&[&viewer]);
    let schedule = in_an_hour();
    let [_, declined, others, muted, deleted] = ["Gig", "Declined", "Others", "Muted", "Deleted"]
        .map(|title| band.event(&calendar, title, &schedule));
    band.answer(&viewer, &declined.path, "no");
    let owner_id = band.user_id(&owner);
    let changes = json!({ "audience": chosen(&[&owner_id]) });
    band.change(&owner, &others.path, &changes);
    let path = format!("{}/reminders", muted.path);
    band.send(Method::PUT, &path, &viewer, &json!([]));
    band.send(Method::DELETE, &deleted.path, &owner, &Value::Null);

    band.pass_a_second();
    eventually(|| !service.titles("phone").is_empty());
    assert_eq!(service.titles("phone"), ["Gig"]);
}

#[test]
fn devices_that_are_gone_get_no_more_reminders() {
    let service = PushService::open();
    let mut band = Band::new();
    let [gone, logged_out] = ["viewer", "editor"].map(|role| band.member(role));
    let forgotten = band.server.token("viewer@example.org", PASSWORD);
    let owner = band.owner.clone();
    for (token, status, device) in [
        (&owner, 201, "owner"),
        (&gone, 410, "gone"),
        (&logged_out, 201, "loggedOut"),
        (&forgotten, 201, "forgotten"),
    ] {
        band.register(token, &format!("{}/{status}/{device}", service.url));
    }
    let calendar = band.reminded_calendar(&[&owner, &gone, &logged_out]);
    band.send(Method::POST, "/auth/logout", &logged_out, &Value::Null);
    band.send(Method::DELETE, "/push/device", &forgotten, &Value::Null);

    for title in ["First", "Second"] {
        band.event(&calendar, title, &in_an_hour());
        band.pass_a_second();
        eventually(|| service.titles("owner").contains(&title.to_owned()));
    }
    assert_eq!(service.titles("gone"), ["First"]);
    let others = ["loggedOut", "forgotten"].map(|device| service.titles(device));
    assert_eq!(others, [const { Vec::<String>::new() }; 2]);
}
