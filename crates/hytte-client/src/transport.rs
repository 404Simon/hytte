use std::time::Duration;

use futures_util::future::BoxFuture;
use reqwest::Response;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::error::{Error, Result};
use crate::server::ServerAddress;

const TIMEOUT: Duration = Duration::from_secs(30);

pub trait Transport: Send + Sync {
    fn send(&self, call: Call) -> BoxFuture<'_, Result<Box<RawValue>>>;
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Call {
    pub method: Method,
    pub path: String,
    pub body: Option<Box<RawValue>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl From<Method> for reqwest::Method {
    fn from(method: Method) -> Self {
        match method {
            Method::Get => Self::GET,
            Method::Post => Self::POST,
            Method::Put => Self::PUT,
            Method::Patch => Self::PATCH,
            Method::Delete => Self::DELETE,
        }
    }
}

pub struct Http {
    client: reqwest::Client,
    server: ServerAddress,
    token: Option<String>,
}

impl Http {
    pub const fn new(
        client: reqwest::Client,
        server: ServerAddress,
        token: Option<String>,
    ) -> Self {
        Self {
            client,
            server,
            token,
        }
    }

    fn request(&self, method: Method, path: &str) -> reqwest::RequestBuilder {
        let request = self
            .client
            .request(method.into(), self.server.endpoint(path));
        match &self.token {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }

    pub async fn live(&self) -> Result<Response> {
        accepted(self.request(Method::Get, "/live")).await
    }
}

impl Transport for Http {
    fn send(&self, call: Call) -> BoxFuture<'_, Result<Box<RawValue>>> {
        Box::pin(async move {
            let mut request = self.request(call.method, &call.path).timeout(TIMEOUT);
            if let Some(body) = &call.body {
                request = request.json(body);
            }
            let answer = accepted(request).await?.text().await?;
            if answer.is_empty() {
                Ok(RawValue::NULL.to_owned())
            } else {
                RawValue::from_string(answer).map_err(Error::Unreadable)
            }
        })
    }
}

async fn accepted(request: reqwest::RequestBuilder) -> Result<Response> {
    let response = request.send().await?;
    if response.status().is_success() {
        Ok(response)
    } else {
        Err(Error::refused(&response))
    }
}
