use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use reqwest::blocking::Response;
use reqwest::{Method, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

pub struct Band {
    pub server: Server,
    pub admin: String,
    pub owner: String,
    pub path: String,
    dir: TempDir,
    google: Option<String>,
}

impl Band {
    pub fn new() -> Self {
        Self::start(None)
    }

    pub fn with_google(google: &str) -> Self {
        Self::start(Some(google.to_owned()))
    }

    fn start(google: Option<String>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let server = start_server(&dir, google.as_deref());
        let admin = server.token(EMAIL, PASSWORD);
        let owner = sign_up(&server, &admin, "owner@example.org");
        let path = create_project(&server, &owner, "Band");
        Self {
            server,
            admin,
            owner,
            path,
            dir,
            google,
        }
    }

    pub fn data_dir(&self) -> &Path {
        self.dir.path()
    }

    pub fn restart(&mut self) {
        self.server = start_server(&self.dir, self.google.as_deref());
    }

    pub fn member(&self, role: &str) -> String {
        let member = sign_up(&self.server, &self.admin, &format!("{role}@example.org"));
        self.server.join(&self.path, &self.owner, &member, role);
        member
    }

    pub fn send(&self, method: Method, path: &str, token: &str, body: &Value) -> Response {
        self.server
            .request(method, path)
            .bearer_auth(token)
            .json(body)
            .send()
            .unwrap()
    }

    pub fn project(&self, name: &str) -> String {
        create_project(&self.server, &self.owner, name)
    }

    pub fn outsider(&self) -> String {
        sign_up(&self.server, &self.admin, "outsider@example.org")
    }

    pub fn calendar(&self, project_path: &str, name: &str) -> String {
        let body = json!({ "name": name, "color": "#33b679" });
        let path = format!("{project_path}/calendars");
        let calendar: Value = self
            .send(Method::POST, &path, &self.owner, &body)
            .json()
            .unwrap();
        calendar["id"].as_str().unwrap().to_owned()
    }

    pub fn get<T: DeserializeOwned>(&self, path: &str, token: &str) -> T {
        self.send(Method::GET, path, token, &Value::Null)
            .json()
            .unwrap()
    }

    pub fn subscriptions(&self, token: &str) -> Vec<Value> {
        self.get("/subscriptions", token)
    }

    pub fn personal(&self, token: &str) -> String {
        let projects: Vec<Value> = self.get("/projects", token);
        let personal = projects
            .iter()
            .find(|project| project["kind"] == "personal")
            .unwrap();
        format!("/projects/{}", personal["id"].as_str().unwrap())
    }

    pub fn link(&self, token: &str, subscription: &str, access: &str) -> StatusCode {
        let path = format!("{subscription}{}", self.path);
        self.send(Method::PUT, &path, token, &json!({ "access": access }))
            .status()
    }

    pub fn copy_of(&self, project: &str, token: &str) -> Value {
        self.get(&format!("{project}/changes"), token)
    }

    pub fn titles(&self, project: &str, token: &str) -> Vec<String> {
        let mut titles: Vec<_> = self.copy_of(project, token)["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|event| event["title"].as_str().unwrap().to_owned())
            .collect();
        titles.sort();
        titles
    }
}

pub fn eventually(mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "it never happens"
        );
        sleep(Duration::from_millis(20));
    }
}

fn start_server(dir: &TempDir, google: Option<&str>) -> Server {
    let mut command = command_with_admin(dir.path());
    command.envs(google.map(|address| ("HYTTE_GOOGLE_URL", address)));
    Server::start(&mut command)
}

fn sign_up(server: &Server, admin: &str, email: &str) -> String {
    server.add_member(admin, email, PASSWORD);
    server.token(email, PASSWORD)
}

fn create_project(server: &Server, owner: &str, name: &str) -> String {
    let project: Value = server
        .request(Method::POST, "/projects")
        .bearer_auth(owner)
        .json(&json!({ "name": name }))
        .send()
        .unwrap()
        .json()
        .unwrap();
    format!("/projects/{}", project["id"].as_str().unwrap())
}
