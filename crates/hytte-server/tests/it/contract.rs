use std::sync::LazyLock;

use reqwest::blocking::Request;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

const DOCUMENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../openapi.json");

static OPENAPI: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(&file()).unwrap());

fn file() -> String {
    std::fs::read_to_string(DOCUMENT).unwrap()
}

#[test]
fn the_openapi_file_is_current() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_hytte-server"))
        .arg("openapi")
        .output()
        .unwrap();
    assert!(
        String::from_utf8(output.stdout).unwrap() == file(),
        "openapi.json is out of date, run `just openapi`"
    );
}

pub struct Exchange {
    operation: &'static Value,
    name: String,
    request: Value,
}

impl Exchange {
    pub fn new(request: &Request) -> Self {
        let name = format!("{} {}", request.method(), request.url().path());
        let body = request.body().and_then(|body| body.as_bytes());
        Self {
            operation: operation(request.method(), request.url().path())
                .unwrap_or_else(|| panic!("{name} is not documented")),
            name,
            request: parse(body.unwrap_or_default()),
        }
    }

    pub fn check(&self, status: StatusCode, response: &[u8]) {
        let documented = &self.operation["responses"][status.as_str()];
        assert!(
            documented.is_object(),
            "{} answers with the undocumented status {status}",
            self.name
        );
        self.check_body(&self.operation["requestBody"], &self.request);
        self.check_body(documented, &parse(response));
    }

    fn check_body(&self, documented: &Value, body: &Value) {
        let schema = &documented["content"]["application/json"]["schema"];
        if schema.is_null() {
            assert!(body.is_null(), "{} has an undocumented body", self.name);
            return;
        }
        let schema = json!({ "allOf": [schema], "components": OPENAPI["components"] });
        if let Err(error) = jsonschema::validate(&schema, body) {
            panic!("{} does not match openapi.json: {error}", self.name);
        }
    }
}

fn operation(method: &Method, path: &str) -> Option<&'static Value> {
    let path = path.strip_prefix("/api/v1")?;
    let paths = OPENAPI["paths"].as_object().unwrap();
    let (_, item) = paths.iter().find(|(template, _)| matches(template, path))?;
    item.get(method.as_str().to_lowercase())
}

fn matches(template: &str, path: &str) -> bool {
    template.split('/').count() == path.split('/').count()
        && template
            .split('/')
            .zip(path.split('/'))
            .all(|(expected, actual)| expected == actual || expected.starts_with('{'))
}

fn parse(body: &[u8]) -> Value {
    if body.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(body).unwrap()
}
