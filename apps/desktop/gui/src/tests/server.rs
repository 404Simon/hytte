use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

use hytte_client::ServerAddress;
use hytte_client::core::Date;
use jiff::ToSpan;
use serde_json::{Value, json};

pub const ADA: &str = "01a2bd49-0000-7000-8000-000000000001";
pub const BO: &str = "01a2bd49-0000-7000-8000-000000000002";
pub const CHOIR: &str = "01a2bd49-0000-7000-8000-000000000010";
pub const WORK: &str = "01a2bd49-0000-7000-8000-000000000021";
pub const HOME: &str = "01a2bd49-0000-7000-8000-000000000022";
pub const INVITE: &str = "01a2bd49-0000-7000-8000-000000000301";
pub const NEWS: &str = "01a2bd49-0000-7000-8000-000000000302";
pub const CONCERT: &str = "01a2bd49-0000-7000-8000-000000000201";
pub const CREATED: &str = "01a2bd49-0000-7000-8000-000000000012";
pub const CONCERTS: &str = "01a2bd49-0000-7000-8000-000000000011";
pub const FEED: &str = "01a2bd49-0000-7000-8000-000000000401";
pub const GARDEN: &str = "01a2bd49-0000-7000-8000-000000000404";
pub const ACCOUNT: &str = "01a2bd49-0000-7000-8000-000000000402";
const GOOGLE_FEED: &str = "01a2bd49-0000-7000-8000-000000000403";
const PERSONAL: &str = "01a2bd49-0000-7000-8000-000000000020";
const PASSWORD: &str = "correct-horse";

pub struct Server {
    pub address: ServerAddress,
    content: Arc<Mutex<Content>>,
}

struct Content {
    today: Date,
    revision: i64,
    answers: Vec<Value>,
    requests: Vec<String>,
    written: Vec<(String, Value)>,
    created: Vec<Value>,
    sidebar: Value,
    is_invited: bool,
    is_read: bool,
}

impl Server {
    pub fn start(today: Date) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("port");
        let address = format!("http://{}", listener.local_addr().expect("address"));
        let content = Arc::new(Mutex::new(Content {
            today,
            revision: 1,
            answers: Vec::new(),
            requests: Vec::new(),
            written: Vec::new(),
            created: Vec::new(),
            sidebar: json!({
                "calendarOrder": [], "hiddenCalendars": [], "hiddenProjects": [], "projectOrder": [],
            }),
            is_invited: true,
            is_read: false,
        }));
        let served = Arc::clone(&content);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let content = Arc::clone(&served);
                thread::spawn(move || serve(&stream.expect("connection"), &content));
            }
        });
        Self {
            address: address.parse().expect("address"),
            content,
        }
    }

    pub fn written(&self) -> Vec<(String, Value)> {
        self.content.lock().expect("content").written.clone()
    }

    pub fn requests(&self) -> Vec<String> {
        self.content.lock().expect("content").requests.clone()
    }
}

fn serve(mut stream: &TcpStream, content: &Mutex<Content>) {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).expect("request");
    let target = line.replace("/api/v1", "");
    let mut head = String::new();
    let mut length = 0;
    while line != "\r\n" {
        line.clear();
        reader.read_line(&mut line).expect("header");
        let header = line.to_lowercase();
        head.push_str(&header);
        if let Some(value) = header.strip_prefix("content-length:") {
            length = value.trim().parse().expect("length");
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).expect("body");
    let body = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let (status, answer) = {
        let mut content = content.lock().expect("content");
        let is_allowed = head.contains("authorization:") || target.contains("/auth/login");
        content.requests.push(head);
        if is_allowed {
            content.answer(&target, &body)
        } else {
            (401, Value::Null)
        }
    };
    let answer = if status == 200 {
        answer.to_string()
    } else {
        String::new()
    };
    let length = answer.len();
    write!(
        stream,
        "HTTP/1.1 {status} \r\nconnection: close\r\ncontent-length: {length}\r\n\r\n{answer}"
    )
    .expect("answer");
}

impl Content {
    fn answer(&mut self, target: &str, body: &Value) -> (u16, Value) {
        let user = json!({
            "id": ADA, "name": "Ada", "email": "ada@example.org", "language": "en", "role": "admin",
        });
        let mut words = target.split([' ', '?']);
        let route = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        if !matches!(route, ("GET", _) | (_, "/auth/login")) {
            self.revision += 1;
            let request = format!("{} {}", route.0, route.1);
            self.written.push((request, body.clone()));
        }
        if ["/subscriptions", "/google"]
            .iter()
            .any(|path| route.1.starts_with(path))
        {
            return connected(route, body);
        }
        if ["/users", "/invites", "/admin"]
            .iter()
            .any(|path| route.1.starts_with(path))
        {
            return administered(route, body);
        }
        let answer = match route {
            ("POST", "/auth/login") if body["password"] != PASSWORD => return (401, Value::Null),
            ("POST", "/auth/login") => json!({"token": "token", "user": user}),
            ("GET", "/auth/me") => user,
            ("GET", "/projects") => json!([
                {"id": PERSONAL, "revision": self.revision, "role": "owner", "kind": "personal"},
                {"id": CHOIR, "revision": self.revision, "role": "owner", "kind": "shared", "name": "Choir"},
            ]),
            ("GET", "/inbox") => self.inbox(),
            ("POST", "/inbox/read") => {
                self.is_read = true;
                Value::Null
            }
            ("POST", "/auth/password") if body["currentPassword"] != PASSWORD => {
                return (403, Value::Null);
            }
            ("POST", "/auth/password" | "/auth/logout") => Value::Null,
            ("POST", path) if path.starts_with("/project-invites/") => {
                self.is_invited = false;
                Value::Null
            }
            ("GET", "/sidebar") => self.sidebar.clone(),
            ("PUT", "/sidebar") => {
                self.sidebar = body.clone();
                Value::Null
            }
            ("GET", path) if path.ends_with("/invites") => json!([
                {"id": INVITE, "email": "mira@example.org", "role": "viewer"},
            ]),
            ("GET", path) if path.ends_with("/trash") => json!({
                "calendars": [],
                "events": [{
                    "id": CONCERT, "calendarId": CONCERTS, "title": "Old rehearsal",
                    "firstDay": self.today, "deletedAt": 1_767_000_000,
                }],
                "occurrences": [],
            }),
            ("POST", path) if path.ends_with("/invites") => json!({
                "id": INVITE, "email": body["email"], "role": body["role"], "token": "secret",
            }),
            ("POST", path) if path.ends_with("/calendars") => calendar(CREATED, "New", "#d50000"),
            ("PATCH" | "PUT" | "DELETE", path) if path.starts_with("/projects/") => Value::Null,
            ("GET", path) if path.ends_with("/members") => json!([
                {"id": ADA, "name": "Ada", "email": "ada@example.org", "role": "editor"},
                {"id": BO, "name": "Bo", "email": "bo@example.org", "role": "owner"},
            ]),
            ("GET", path) if path.contains(PERSONAL) => self.personal(),
            ("GET", path) if path.contains(CHOIR) => self.choir(),
            ("PUT", path) if path.ends_with("/answer") => {
                self.answers.push(body["answer"].clone());
                Value::Null
            }
            ("POST", "/events") => {
                let mut event = body.clone();
                event["exceptions"] = json!([]);
                event["answers"] = json!([]);
                event["extras"] = json!([]);
                event["locked"] = json!(false);
                self.created.push(event);
                Value::Null
            }
            ("DELETE", path) if path.starts_with("/events/") => {
                self.created
                    .retain(|event| !path.ends_with(event["id"].as_str().unwrap_or("-")));
                Value::Null
            }
            ("PATCH" | "POST" | "PUT", path) if path.starts_with("/events/") => Value::Null,
            _ => return (404, Value::Null),
        };
        (200, answer)
    }

    fn inbox(&self) -> Value {
        let invite = json!({
            "id": INVITE, "projectName": "Garden", "role": "editor", "invitedBy": "Mira",
        });
        let schedule = |hours| self.event(CONCERT, CONCERTS, "", hours)["schedule"].clone();
        let details =
            |hours| json!({"cancelled": false, "location": "", "schedule": schedule(hours)});
        json!({
            "projectInvites": if self.is_invited { vec![invite] } else { Vec::new() },
            "eventInvites": [{
                "eventId": CONCERT, "projectId": CHOIR, "title": "Concert in the lighthouse",
                "invitedBy": "Bo", "schedule": schedule([19, 21]),
            }],
            "news": [{
                "id": NEWS, "projectId": CHOIR,
                "itemId": CONCERT, "causedBy": "Bo", "createdAt": 1_767_000_000,
                "read": self.is_read,
                "content": {
                    "kind": "eventChanged", "title": "Concert in the lighthouse",
                    "before": details([18, 20]), "after": details([19, 21]),
                },
            }],
        })
    }

    fn personal(&self) -> Value {
        let morning = |index: u8| {
            let id = format!("01a2bd49-0000-7000-8000-0000000001{index:02}");
            self.event(
                &id,
                WORK,
                &format!("Meeting {index}"),
                [8 + index, 9 + index],
            )
        };
        let mut standup = morning(10);
        standup["title"] = json!("Standup");
        standup["schedule"]["repeat"] = json!({"rule": "FREQ=DAILY", "end": {"kind": "never"}});
        let events = (0..10).map(morning).chain([standup]);
        json!({
            "calendars": [calendar(WORK, "Work", "#3f51b5"), calendar(HOME, "Home", "#33b679")],
            "events": events.chain(self.created.iter().cloned()).collect::<Vec<_>>(),
            "removed": [],
            "revision": self.revision,
        })
    }

    fn choir(&self) -> Value {
        let mut concert = self.event(CONCERT, CONCERTS, "Concert in the lighthouse", [19, 21]);
        concert["location"] = json!("Lighthouse, https://example.org/map");
        concert["description"] = json!("Sound check at five");
        concert["audience"] = json!({"kind": "chosen", "members": [ADA, BO]});
        concert["answers"] = self.answers.last().map_or_else(
            || json!([]),
            |answer| json!([{"userId": ADA, "answer": answer}]),
        );
        concert["extras"] = json!([{
            "attachments": [{"title": "Program", "url": "https://example.org/program"}],
            "callRequested": false,
            "calls": [
                {"kind": "video", "url": "https://example.org/call", "code": "1234"},
                {"kind": "phone", "url": "tel:+4930123456", "label": "+49 30 123456"},
            ],
            "free": true,
            "guests": [{
                "email": "mira@example.org", "comment": "A bit later", "companions": 2,
                "optional": true, "answer": "maybe",
            }],
            "private": true,
            "rooms": ["Tower"],
            "organizer": "Bo",
            "url": "https://example.org/event",
        }]);
        let tomorrow = self.today + 1.day();
        let mut trip = self.event(
            "01a2bd49-0000-7000-8000-000000000202",
            CONCERTS,
            "Trip",
            [0, 0],
        );
        trip["schedule"]["span"] =
            json!({"kind": "allDay", "start": tomorrow, "end": tomorrow + 3.days()});
        json!({
            "calendars": [calendar(CONCERTS, "Concerts", "#d50000")],
            "events": [concert, trip],
            "removed": [],
            "revision": self.revision,
        })
    }

    fn event(&self, id: &str, calendar: &str, title: &str, hours: [u8; 2]) -> Value {
        let [start, end] = hours
            .map(|hour| json!({"local": format!("{}T{hour:02}:00:00", self.today), "zone": "UTC"}));
        json!({
            "id": id, "calendarId": calendar, "title": title, "description": "", "location": "",
            "schedule": {"span": {"kind": "timed", "start": start, "end": end}, "repeat": null},
            "exceptions": [], "audience": {"kind": "everyone"}, "answers": [], "extras": [],
            "locked": false,
        })
    }
}

fn connected(route: (&str, &str), body: &Value) -> (u16, Value) {
    let answer = match route {
        ("GET", "/subscriptions") => json!([
            subscription(
                FEED,
                "Holidays",
                &json!({
                    "kind": "address", "address": "https://example.org/holidays.ics",
                })
            ),
            subscription(
                GOOGLE_FEED,
                "Training",
                &json!({
                    "kind": "google", "editable": true, "email": "ada@example.com",
                })
            ),
        ]),
        ("GET", "/google") => json!({
            "configured": true,
            "accounts": [{"id": ACCOUNT, "email": "ada@example.com", "expired": false}],
        }),
        ("GET", path) if path.starts_with("/google/accounts/") => json!([
            {"id": "training", "name": "Training", "color": "#33b679", "subscriptionId": GOOGLE_FEED},
            {"id": "family", "name": "Family", "color": "#d50000"},
        ]),
        ("POST", "/google/accounts") if body["code"] != "4/0A" => return (403, Value::Null),
        ("POST", "/google/accounts") => json!({"id": ACCOUNT}),
        ("POST", path) if path.starts_with("/google/accounts/") => json!({"id": GOOGLE_FEED}),
        ("POST", "/subscriptions") if body["address"] == "https://example.org" => {
            return (422, Value::Null);
        }
        ("POST" | "PUT" | "DELETE", _) => Value::Null,
        _ => return (404, Value::Null),
    };
    (200, answer)
}

fn administered(route: (&str, &str), body: &Value) -> (u16, Value) {
    let answer = match route {
        ("GET", "/users") => json!([
            {"id": ADA, "name": "Ada", "email": "ada@example.org", "language": "en", "role": "admin"},
            {"id": BO, "name": "Bo", "email": "bo@example.org", "language": "de", "role": "member"},
        ]),
        ("POST", path) if path.ends_with("/password-reset") => {
            json!({"token": "secret", "expiresAt": 1_767_000_000})
        }
        ("PATCH" | "DELETE", path) if path.ends_with(ADA) => return (409, Value::Null),
        ("GET", "/invites") => json!([{"id": INVITE, "expiresAt": 1_767_000_000}]),
        ("POST", "/invites") if !body["email"].is_null() => return (501, Value::Null),
        ("POST", "/invites") => {
            json!({"id": INVITE, "token": "secret", "expiresAt": 1_767_000_000})
        }
        ("GET", "/admin/settings") => json!({"ownersInviteNewPeople": false}),
        ("GET", "/admin/projects") => json!([{"id": GARDEN, "name": "Garden"}]),
        ("GET", "/admin/google") => json!({}),
        ("PUT" | "PATCH" | "DELETE", _) => Value::Null,
        _ => return (404, Value::Null),
    };
    (200, answer)
}

fn subscription(id: &str, name: &str, source: &Value) -> Value {
    json!({
        "id": id, "name": name, "color": "#33b679", "source": source, "links": [],
        "failed": false, "loadedAt": 1_767_000_000, "unreadable": 0,
    })
}

fn calendar(id: &str, name: &str, color: &str) -> Value {
    json!({
        "id": id, "name": name, "color": color,
        "preferences": {"reminders": {"allDay": [], "timed": []}},
    })
}
