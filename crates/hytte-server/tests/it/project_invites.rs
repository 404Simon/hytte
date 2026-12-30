use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};
use crate::smtp::Inbox;

const BOB: &str = "bob@example.org";
const EVE: &str = "eve@example.org";
const NEW: &str = "new@example.org";

struct Band {
    server: Server,
    admin: String,
    bob: String,
    eve: String,
    path: String,
    _dir: TempDir,
}

impl Band {
    fn owned_by_bob() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::start(&mut command_with_admin(dir.path()));
        Self::on(server, dir)
    }

    fn on(server: Server, dir: TempDir) -> Self {
        let admin = server.token(EMAIL, PASSWORD);
        let [bob, eve] = [BOB, EVE].map(|email| {
            server.add_member(&admin, email, PASSWORD);
            server.token(email, PASSWORD)
        });
        let mut band = Self {
            server,
            admin,
            bob,
            eve,
            path: String::new(),
            _dir: dir,
        };
        let project: Value = band
            .send(
                Method::POST,
                "/projects",
                &band.bob,
                &json!({ "name": "Band" }),
            )
            .json()
            .unwrap();
        band.path = format!("/projects/{}", project["id"].as_str().unwrap());
        band
    }

    fn send(&self, method: Method, path: &str, token: &str, body: &Value) -> Response {
        self.server
            .request(method, path)
            .bearer_auth(token)
            .json(body)
            .send()
            .unwrap()
    }

    fn get(&self, path: &str, token: &str) -> Value {
        self.send(Method::GET, path, token, &Value::Null)
            .json()
            .unwrap()
    }

    fn invite(&self, token: &str, email: &str) -> Response {
        let body = json!({ "email": email, "role": "editor" });
        self.send(
            Method::POST,
            &format!("{}/invites", self.path),
            token,
            &body,
        )
    }

    fn pending(&self) -> Value {
        self.get(&format!("{}/invites", self.path), &self.bob)
    }

    fn members(&self) -> Vec<Value> {
        let members = self.get(&format!("{}/members", self.path), &self.bob);
        members
            .as_array()
            .unwrap()
            .iter()
            .map(|member| json!([member["email"], member["role"]]))
            .collect()
    }

    fn received(&self, token: &str) -> Value {
        self.get("/inbox", token)["projectInvites"].clone()
    }

    fn answer(&self, token: &str, invite: &Value, answer: &str) -> StatusCode {
        let id = invite["id"].as_str().unwrap();
        let path = format!("/project-invites/{id}/{answer}");
        self.send(Method::POST, &path, token, &Value::Null).status()
    }

    fn sign_up(&self, token: &Value, email: &str) -> Response {
        self.server
            .request(Method::POST, "/invites/accept")
            .json(&json!({
                "token": token,
                "email": email,
                "name": "New",
                "password": PASSWORD,
                "language": "en"
            }))
            .send()
            .unwrap()
    }

    fn let_owners_invite_new_people(&self, allowed: bool) {
        let settings = json!({ "ownersInviteNewPeople": allowed });
        let response = self.send(Method::PUT, "/admin/settings", &self.admin, &settings);
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(self.get("/admin/settings", &self.admin), settings);
    }
}

#[test]
fn someone_with_an_account_accepts() {
    let band = Band::owned_by_bob();

    let created = band.invite(&band.bob, EVE);

    assert_eq!(created.status(), StatusCode::CREATED);
    let invite: Value = created.json().unwrap();
    assert_eq!(
        invite,
        json!({ "id": invite["id"], "email": EVE, "role": "editor" })
    );
    assert_eq!(band.pending(), json!([invite]));
    assert_eq!(band.members(), [json!([BOB, "owner"])]);
    let received = band.received(&band.eve);
    assert_eq!(
        received,
        json!([{
            "id": invite["id"],
            "projectName": "Band",
            "role": "editor",
            "invitedBy": "Bob"
        }])
    );
    assert_eq!(band.received(&band.admin), json!([]));
    assert_eq!(
        band.answer(&band.admin, &invite, "accept"),
        StatusCode::NOT_FOUND
    );

    assert_eq!(
        band.answer(&band.eve, &invite, "accept"),
        StatusCode::NO_CONTENT
    );

    assert_eq!(
        band.members(),
        [json!([BOB, "owner"]), json!([EVE, "editor"])]
    );
    assert_eq!(band.received(&band.eve), json!([]));
    assert_eq!(band.pending(), json!([]));
    assert_eq!(band.invite(&band.bob, EVE).status(), StatusCode::CONFLICT);
}

#[test]
fn someone_with_an_account_declines() {
    let band = Band::owned_by_bob();
    let invite: Value = band.invite(&band.bob, EVE).json().unwrap();
    assert_eq!(band.invite(&band.bob, EVE).status(), StatusCode::CONFLICT);
    assert_eq!(
        band.answer(&band.admin, &invite, "decline"),
        StatusCode::NOT_FOUND
    );

    assert_eq!(
        band.answer(&band.eve, &invite, "decline"),
        StatusCode::NO_CONTENT
    );

    assert_eq!(band.members(), [json!([BOB, "owner"])]);
    assert_eq!(
        band.answer(&band.eve, &invite, "accept"),
        StatusCode::NOT_FOUND
    );
    assert_eq!(band.invite(&band.bob, EVE).status(), StatusCode::CREATED);
}

#[test]
fn someone_new_signs_up_and_then_decides() {
    let band = Band::owned_by_bob();
    let invite: Value = band.invite(&band.bob, NEW).json().unwrap();
    assert_eq!(band.pending()[0]["email"], NEW);

    let other = band.sign_up(&invite["token"], "other@example.org");
    assert_eq!(other.status(), StatusCode::FORBIDDEN);
    let signed_up = band.sign_up(&invite["token"], NEW);

    assert_eq!(signed_up.status(), StatusCode::CREATED);
    let body: Value = signed_up.json().unwrap();
    let new = body["token"].as_str().unwrap();
    assert_eq!(band.members(), [json!([BOB, "owner"])]);
    assert_eq!(band.received(new)[0]["id"], invite["id"]);
    assert_eq!(band.answer(new, &invite, "accept"), StatusCode::NO_CONTENT);
    assert_eq!(
        band.members(),
        [json!([BOB, "owner"]), json!([NEW, "editor"])]
    );
}

#[test]
fn a_link_shows_who_invites_to_what_until_it_is_used() {
    let band = Band::owned_by_bob();
    let invite: Value = band.invite(&band.bob, NEW).json().unwrap();
    let lookup = || {
        band.server
            .request(Method::POST, "/invites/lookup")
            .json(&json!({ "token": invite["token"] }))
            .send()
            .unwrap()
    };
    let members = band.get(&format!("{}/members", band.path), &band.bob);

    assert_eq!(
        lookup().json::<Value>().unwrap(),
        json!({ "email": NEW, "projectName": "Band", "invitedBy": members[0]["name"] })
    );

    band.sign_up(&invite["token"], NEW);
    assert_eq!(lookup().status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_link_also_works_for_an_existing_account() {
    let band = Band::owned_by_bob();
    let invite: Value = band.invite(&band.bob, NEW).json().unwrap();
    let claim = || {
        let body = json!({ "token": invite["token"] });
        band.send(Method::POST, "/invites/claim", &band.eve, &body)
            .status()
    };

    assert_eq!(claim(), StatusCode::NO_CONTENT);

    assert_eq!(band.received(&band.eve)[0]["id"], invite["id"]);
    assert_eq!(claim(), StatusCode::NOT_FOUND);
    assert_eq!(
        band.sign_up(&invite["token"], NEW).status(),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn a_revoked_invite_is_gone_for_everyone() {
    let band = Band::owned_by_bob();
    let for_eve: Value = band.invite(&band.bob, EVE).json().unwrap();
    let for_new: Value = band.invite(&band.bob, NEW).json().unwrap();

    for invite in [&for_eve, &for_new] {
        let path = format!("{}/invites/{}", band.path, invite["id"].as_str().unwrap());
        let revoked = band.send(Method::DELETE, &path, &band.bob, &Value::Null);
        assert_eq!(revoked.status(), StatusCode::NO_CONTENT);
    }

    assert_eq!(band.received(&band.eve), json!([]));
    let signed_up = band.sign_up(&for_new["token"], NEW);
    assert_eq!(signed_up.status(), StatusCode::NOT_FOUND);
}

#[test]
fn admins_see_and_revoke_invites_to_the_server() {
    let band = Band::owned_by_bob();
    let invite: Value = band.invite(&band.bob, NEW).json().unwrap();
    let open = band.get("/invites", &band.admin);
    assert_eq!(open[0]["email"], NEW);

    let path = format!("/invites/{}", open[0]["id"].as_str().unwrap());
    let revoked = band.send(Method::DELETE, &path, &band.admin, &Value::Null);

    assert_eq!(revoked.status(), StatusCode::NO_CONTENT);
    assert_eq!(band.pending(), json!([]));
    let signed_up = band.sign_up(&invite["token"], NEW);
    assert_eq!(signed_up.status(), StatusCode::NOT_FOUND);
}

#[test]
fn admins_decide_whether_owners_invite_new_people() {
    let band = Band::owned_by_bob();
    band.let_owners_invite_new_people(false);

    assert_eq!(band.invite(&band.bob, NEW).status(), StatusCode::FORBIDDEN);
    assert_eq!(band.invite(&band.bob, EVE).status(), StatusCode::CREATED);
    assert_eq!(band.invite(&band.admin, NEW).status(), StatusCode::CREATED);

    band.let_owners_invite_new_people(true);
    let response = band.invite(&band.bob, "newer@example.org");
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[test]
fn invites_arrive_by_email() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    let band = Band::on(server, dir);

    band.invite(&band.bob, EVE);
    let mail = inbox.next();
    assert_eq!(mail.to, EVE);
    assert_eq!(mail.subject, "Bob invited you to \"Band\"");
    assert!(mail.body.contains("https://example.org/hytte/"));

    let invite: Value = band.invite(&band.bob, NEW).json().unwrap();
    let mail = inbox.next();
    assert_eq!(mail.to, NEW);
    assert_eq!(invite.get("token"), None);
    let signed_up = band.sign_up(&json!(mail.token("invite")), NEW);
    assert_eq!(signed_up.status(), StatusCode::CREATED);

    let shared: Value = band
        .invite(&band.admin, "newer@example.org")
        .json()
        .unwrap();
    assert_eq!(inbox.next().token("invite"), shared["token"]);
}

#[test]
fn a_member_emails_twenty_invites_a_day() {
    let dir = tempfile::tempdir().unwrap();
    let inbox = Inbox::open();
    let server = Server::start_with_mail(dir.path(), &inbox.smtp_url);
    let band = Band::on(server, dir);
    band.let_owners_invite_new_people(true);
    let invite = |token: &str, index: u32| {
        band.invite(token, &format!("guest{index}@example.org"))
            .status()
    };
    for index in 0..20 {
        assert_eq!(invite(&band.bob, index), StatusCode::CREATED);
        inbox.next();
    }

    assert_eq!(invite(&band.bob, 0), StatusCode::CONFLICT);
    assert_eq!(invite(&band.bob, 20), StatusCode::TOO_MANY_REQUESTS);
    assert!(inbox.is_empty());
    assert_eq!(invite(&band.admin, 20), StatusCode::CREATED);
}

#[test]
fn an_owner_who_loses_the_project_loses_their_invites() {
    for (method, change) in [
        (Method::PATCH, json!({ "role": "editor" })),
        (Method::DELETE, Value::Null),
    ] {
        let band = Band::owned_by_bob();
        band.server.join(&band.path, &band.bob, &band.eve, "editor");
        let members = band.get(&format!("{}/members", band.path), &band.bob);
        let [bob, eve] = [0, 1].map(|index| {
            let id = members[index]["id"].as_str().unwrap();
            format!("{}/members/{id}", band.path)
        });
        let owner = json!({ "role": "owner" });
        band.send(Method::PATCH, &eve, &band.bob, &owner);
        let bobs: Value = band.invite(&band.bob, NEW).json().unwrap();
        let eves: Value = band.invite(&band.eve, "newer@example.org").json().unwrap();

        let changed = band.send(method, &bob, &band.eve, &change);

        assert_eq!(changed.status(), StatusCode::NO_CONTENT);
        let signed_up = band.sign_up(&bobs["token"], NEW);
        assert_eq!(signed_up.status(), StatusCode::NOT_FOUND);
        let kept = band.sign_up(&eves["token"], "newer@example.org");
        assert_eq!(kept.status(), StatusCode::CREATED);
    }
}

#[test]
fn a_removed_account_leaves_no_invites_behind() {
    let band = Band::owned_by_bob();
    let invite: Value = band.invite(&band.bob, NEW).json().unwrap();
    band.server.join(&band.path, &band.bob, &band.eve, "editor");
    let members = band.get(&format!("{}/members", band.path), &band.bob);
    let bob = format!("/users/{}", members[0]["id"].as_str().unwrap());

    let removed = band.send(Method::DELETE, &bob, &band.admin, &Value::Null);

    assert_eq!(removed.status(), StatusCode::NO_CONTENT);
    let signed_up = band.sign_up(&invite["token"], NEW);
    assert_eq!(signed_up.status(), StatusCode::NOT_FOUND);
}
