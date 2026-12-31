use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};

use reqwest::Method;
use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::header::CONTENT_TYPE;
use serde::Serialize;
use serde_json::{Value, json};

use crate::contract::Exchange;

pub const EMAIL: &str = "ada@example.org";
pub const PASSWORD: &str = "correct horse";

pub struct Server {
    process: Child,
    url: String,
    metrics_url: String,
}

impl Server {
    pub fn start(command: &mut Command) -> Self {
        let mut process = command.spawn().unwrap();
        let mut logs = BufReader::new(process.stdout.take().unwrap())
            .lines()
            .map_while(Result::ok);
        let mut address_after = |text: &str| {
            logs.find_map(|line| Some(line.split_once(text)?.1.to_owned()))
                .expect("the server listens")
        };
        Self {
            metrics_url: address_after("metrics on "),
            url: address_after("listening on "),
            process,
        }
    }

    pub fn start_with_mail(data_dir: &Path, smtp_url: &str) -> Self {
        Self::start(
            command_with_admin(data_dir)
                .env("HYTTE_SMTP_URL", smtp_url)
                .env("HYTTE_MAIL_FROM", "Hytte <hytte@example.org>")
                .env("HYTTE_PUBLIC_URL", "https://example.org/hytte"),
        )
    }

    pub fn request(&self, method: Method, path: &str) -> Request {
        Request(Client::new().request(method, format!("{}/api/v1{path}", self.url)))
    }

    pub fn address(&self) -> &str {
        &self.url
    }

    pub fn metrics(&self) -> String {
        let response = Client::new().get(&self.metrics_url).send().unwrap();
        response.error_for_status().unwrap().text().unwrap()
    }

    pub fn page(&self, path: &str) -> RequestBuilder {
        Client::new().get(format!("{}{path}", self.url))
    }

    pub fn login(&self, email: &str, password: &str) -> Response {
        self.request(Method::POST, "/auth/login")
            .json(&json!({ "email": email, "password": password }))
            .send()
            .unwrap()
    }

    pub fn token(&self, email: &str, password: &str) -> String {
        let body: Value = self.login(email, password).json().unwrap();
        body["token"].as_str().unwrap().to_owned()
    }

    pub fn add_member(&self, admin: &str, email: &str, password: &str) -> Value {
        self.request(Method::POST, "/users")
            .bearer_auth(admin)
            .json(&json!({ "email": email, "name": "Bob", "password": password }))
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .unwrap()
    }

    pub fn join(&self, project_path: &str, inviter: &str, member: &str, role: &str) {
        let user: Value = self.me(member).json().unwrap();
        let invite: Value = self
            .request(Method::POST, &format!("{project_path}/invites"))
            .bearer_auth(inviter)
            .json(&json!({ "email": user["email"], "role": role }))
            .send()
            .unwrap()
            .json()
            .unwrap();
        let id = invite["id"].as_str().unwrap();
        self.request(Method::POST, &format!("/project-invites/{id}/accept"))
            .bearer_auth(member)
            .send()
            .unwrap()
            .error_for_status()
            .unwrap();
    }

    pub fn me(&self, token: &str) -> Response {
        self.request(Method::GET, "/auth/me")
            .bearer_auth(token)
            .send()
            .unwrap()
    }

    pub fn set_language(&self, token: &str, language: &str) {
        self.request(Method::PATCH, "/auth/me")
            .bearer_auth(token)
            .json(&json!({ "language": language }))
            .send()
            .unwrap()
            .error_for_status()
            .unwrap();
    }

    pub fn terminate(mut self) -> ExitStatus {
        let sent = Command::new("kill")
            .arg(self.process.id().to_string())
            .status()
            .unwrap();
        assert!(sent.success());
        self.process.wait().unwrap()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        drop(self.process.kill());
        drop(self.process.wait());
    }
}

pub struct Request(RequestBuilder);

impl Request {
    pub fn bearer_auth(self, token: &str) -> Self {
        Self(self.0.bearer_auth(token))
    }

    pub fn header(self, name: &str, value: &str) -> Self {
        Self(self.0.header(name, value))
    }

    pub fn json(self, body: &impl Serialize) -> Self {
        Self(self.0.json(body))
    }

    pub fn send(self) -> reqwest::Result<Response> {
        let (client, request) = self.0.build_split();
        let request = request?;
        let exchange = Exchange::new(&request);
        let response = client.execute(request)?;
        if !response.status().is_success() || is_stream(&response) {
            return Ok(response);
        }
        let mut answer = http::Response::new(());
        *answer.status_mut() = response.status();
        *answer.headers_mut() = response.headers().clone();
        let body = response.bytes()?;
        exchange.check(answer.status(), &body);
        Ok(answer.map(|()| body).into())
    }
}

fn is_stream(response: &Response) -> bool {
    response
        .headers()
        .get(CONTENT_TYPE)
        .is_some_and(|kind| kind == "text/event-stream")
}

pub fn command(data_dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hytte-server"));
    command
        .env_clear()
        .env("HYTTE_BIND", "127.0.0.1:0")
        .env("HYTTE_METRICS_BIND", "127.0.0.1:0")
        .env("HYTTE_DATA_DIR", data_dir)
        .env("HYTTE_CALENDAR_NETWORKS", "127.0.0.1/32")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

pub fn command_with_admin(data_dir: &Path) -> Command {
    let mut command = command(data_dir);
    command
        .env("HYTTE_ADMIN_EMAIL", EMAIL)
        .env("HYTTE_ADMIN_PASSWORD", PASSWORD);
    command
}
