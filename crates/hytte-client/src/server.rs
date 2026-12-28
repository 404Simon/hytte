use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ServerAddress(Url);

#[derive(Debug, thiserror::Error)]
#[error("a server address looks like hytte.example.org")]
pub struct InvalidAddress;

impl ServerAddress {
    pub(crate) fn endpoint(&self, path: &str) -> String {
        format!("{self}/api/v1{path}")
    }

    #[must_use]
    pub fn page(&self, path: &str) -> String {
        format!("{self}{path}")
    }
}

impl FromStr for ServerAddress {
    type Err = InvalidAddress;

    fn from_str(typed: &str) -> Result<Self, Self::Err> {
        let typed = typed.trim();
        let address = if typed.contains("://") {
            typed.to_owned()
        } else {
            format!("https://{typed}")
        };
        let mut url: Url = address.parse().map_err(|_| InvalidAddress)?;
        if !matches!(url.scheme(), "http" | "https") || !url.has_host() {
            return Err(InvalidAddress);
        }
        url.set_path("");
        url.set_query(None);
        url.set_fragment(None);
        Ok(Self(url))
    }
}

impl TryFrom<String> for ServerAddress {
    type Error = InvalidAddress;

    fn try_from(address: String) -> Result<Self, Self::Error> {
        address.parse()
    }
}

impl From<ServerAddress> for String {
    fn from(address: ServerAddress) -> Self {
        address.to_string()
    }
}

impl fmt::Display for ServerAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0.as_str().trim_end_matches('/'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_address_becomes_the_address_of_the_server() {
        for (typed, address) in [
            ("hytte.example.org", "https://hytte.example.org"),
            (" https://hytte.example.org/ ", "https://hytte.example.org"),
            (
                "https://hytte.example.org/settings?a=b",
                "https://hytte.example.org",
            ),
            ("http://localhost:4800", "http://localhost:4800"),
        ] {
            let server: ServerAddress = typed.parse().unwrap();
            assert_eq!(server.to_string(), address);
        }
    }

    #[test]
    fn other_addresses_are_refused() {
        for typed in ["", "ftp://example.org", "https://", "not an address"] {
            assert!(typed.parse::<ServerAddress>().is_err(), "{typed}");
        }
    }
}
