use reqwest::Method;
use reqwest::blocking::Response;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

pub struct Band {
    pub server: Server,
    pub admin: String,
    pub owner: String,
    pub path: String,
    dir: TempDir,
}

impl Band {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::start(&mut command_with_admin(dir.path()));
        let admin = server.token(EMAIL, PASSWORD);
        let owner = sign_up(&server, &admin, "owner@example.org");
        let path = create_project(&server, &owner, "Band");
        Self {
            server,
            admin,
            owner,
            path,
            dir,
        }
    }

    pub fn restart(&mut self) {
        self.server = Server::start(&mut command_with_admin(self.dir.path()));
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
