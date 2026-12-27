use std::str::FromStr;

use reqwest::Method;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::web_client::{PrivateNetwork, WebClient};

const MAX_BYTES: usize = 5 * 1024 * 1024;

#[derive(Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(try_from = "String")]
#[schema(value_type = String)]
#[sqlx(transparent)]
pub struct Address(String);

#[derive(Debug, thiserror::Error)]
#[error("a calendar address starts with https://, http:// or webcal://")]
pub struct InvalidAddress;

impl FromStr for Address {
    type Err = InvalidAddress;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim();
        let web = match value.split_once("://") {
            Some((scheme, rest)) if scheme.eq_ignore_ascii_case("webcal") => {
                format!("https://{rest}")
            }
            _ => value.to_owned(),
        };
        let url: Url = web.parse().map_err(|_| InvalidAddress)?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(InvalidAddress);
        }
        Ok(Self(url.into()))
    }
}

impl TryFrom<String> for Address {
    type Error = InvalidAddress;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error(transparent)]
    PrivateNetwork(#[from] PrivateNetwork),
    #[error("the file is larger than {MAX_BYTES} bytes")]
    TooLarge,
    #[error(transparent)]
    Address(#[from] InvalidAddress),
    #[error(transparent)]
    Request(reqwest::Error),
}

impl From<reqwest::Error> for DownloadError {
    fn from(error: reqwest::Error) -> Self {
        Self::Request(error.without_url())
    }
}

pub async fn download(
    web_client: &WebClient,
    Address(address): &Address,
) -> Result<String, DownloadError> {
    let url: Url = address.parse().map_err(|_| InvalidAddress)?;
    let request = web_client.request(Method::GET, url)?;
    let mut response = request.send().await?.error_for_status()?;
    let mut content = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if content.len() + chunk.len() > MAX_BYTES {
            return Err(DownloadError::TooLarge);
        }
        content.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8_lossy(&content).into_owned())
}
