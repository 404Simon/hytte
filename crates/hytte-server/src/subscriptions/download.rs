use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use reqwest::Client;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::redirect::{Attempt, Policy};
use serde::{Deserialize, Serialize};
use url::{Host, Url};
use utoipa::ToSchema;

use crate::networks::Networks;

const TIMEOUT: Duration = Duration::from_secs(20);
const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;

const RESERVED: [IpNet; 14] = [
    v4([0, 0, 0, 0], 8),
    v4([10, 0, 0, 0], 8),
    v4([100, 64, 0, 0], 10),
    v4([127, 0, 0, 0], 8),
    v4([169, 254, 0, 0], 16),
    v4([172, 16, 0, 0], 12),
    v4([192, 0, 0, 0], 24),
    v4([192, 168, 0, 0], 16),
    v4([198, 18, 0, 0], 15),
    v4([224, 0, 0, 0], 3),
    v6(0x2001, 0, 23),
    v6(0x2001, 0xdb8, 32),
    v6(0x2002, 0, 16),
    v6(0x3fff, 0, 20),
];
const PUBLIC_V6: IpNet = v6(0x2000, 0, 3);

const fn v4([a, b, c, d]: [u8; 4], length: u8) -> IpNet {
    IpNet::V4(Ipv4Net::new_assert(Ipv4Addr::new(a, b, c, d), length))
}

const fn v6(first: u16, second: u16, length: u8) -> IpNet {
    let ip = Ipv6Addr::new(first, second, 0, 0, 0, 0, 0, 0);
    IpNet::V6(Ipv6Net::new_assert(ip, length))
}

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
    #[error("the address belongs to a private network")]
    PrivateNetwork,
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

#[derive(Clone)]
pub struct Downloader {
    client: Client,
    guard: Guard,
}

#[derive(Clone)]
struct Guard(Arc<Networks>);

impl Downloader {
    pub fn new(allowed: Networks) -> anyhow::Result<Self> {
        let guard = Guard(Arc::new(allowed));
        let on_redirect = guard.clone();
        let client = Client::builder()
            .user_agent("Hytte")
            .timeout(TIMEOUT)
            .no_proxy()
            .dns_resolver(guard.clone())
            .redirect(Policy::custom(move |attempt| on_redirect.follow(attempt)))
            .build()?;
        Ok(Self { client, guard })
    }

    pub async fn download(&self, Address(address): &Address) -> Result<String, DownloadError> {
        let url: Url = address.parse().map_err(|_| InvalidAddress)?;
        if !self.guard.permits_host(&url) {
            return Err(DownloadError::PrivateNetwork);
        }
        let mut response = self.client.get(url).send().await?.error_for_status()?;
        let mut content = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            if content.len() + chunk.len() > MAX_BYTES {
                return Err(DownloadError::TooLarge);
            }
            content.extend_from_slice(&chunk);
        }
        Ok(String::from_utf8_lossy(&content).into_owned())
    }
}

impl Guard {
    fn permits(&self, ip: IpAddr) -> bool {
        let ip = ip.to_canonical();
        let public = (ip.is_ipv4() || PUBLIC_V6.contains(&ip))
            && !RESERVED.iter().any(|network| network.contains(&ip));
        public || self.0.contains(ip)
    }

    fn permits_host(&self, url: &Url) -> bool {
        match url.host() {
            Some(Host::Ipv4(ip)) => self.permits(ip.into()),
            Some(Host::Ipv6(ip)) => self.permits(ip.into()),
            Some(Host::Domain(_)) => true,
            None => false,
        }
    }

    fn follow(&self, attempt: Attempt<'_>) -> reqwest::redirect::Action {
        if attempt.previous().len() > MAX_REDIRECTS {
            attempt.error("too many redirects")
        } else if self.permits_host(attempt.url()) {
            attempt.follow()
        } else {
            attempt.error(DownloadError::PrivateNetwork)
        }
    }
}

impl Resolve for Guard {
    fn resolve(&self, name: Name) -> Resolving {
        let guard = self.clone();
        Box::pin(async move {
            let permitted: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|address| guard.permits(address.ip()))
                .collect();
            if permitted.is_empty() {
                return Err(DownloadError::PrivateNetwork.into());
            }
            let addresses: Addrs = Box::new(permitted.into_iter());
            Ok(addresses)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_and_allowed_addresses_are_permitted() {
        let guard = Guard(Arc::new("192.168.1.0/24".parse().unwrap()));
        for ip in [
            "131.188.16.208",
            "172.15.0.1",
            "2606:4700::1111",
            "::ffff:131.188.16.208",
            "192.168.1.7",
        ] {
            assert!(guard.permits(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "0.0.0.0",
            "10.1.2.3",
            "100.100.100.200",
            "127.0.0.1",
            "169.254.169.254",
            "172.17.0.1",
            "192.168.2.7",
            "224.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "::ffff:127.0.0.1",
            "64:ff9b::7f00:1",
            "2002:7f00:1::",
            "fd00::1",
            "fe80::1",
            "ff02::1",
        ] {
            assert!(!guard.permits(ip.parse().unwrap()), "{ip}");
        }
    }
}
