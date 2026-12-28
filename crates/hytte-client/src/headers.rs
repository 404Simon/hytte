use std::collections::HashMap;
use std::hash::BuildHasher;

use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "HashMap<String, String>", into = "HashMap<String, String>")]
pub struct Headers(HeaderMap);

#[derive(Debug, thiserror::Error)]
#[error("a header needs a valid name and value, and Hytte already uses Authorization")]
pub struct InvalidHeader;

impl Headers {
    pub(crate) fn to_map(&self) -> HeaderMap {
        self.0.clone()
    }
}

impl TryFrom<HashMap<String, String>> for Headers {
    type Error = InvalidHeader;

    fn try_from(typed: HashMap<String, String>) -> Result<Self, Self::Error> {
        let mut headers = HeaderMap::new();
        for (name, value) in &typed {
            let (name, value) = (name.trim(), value.trim());
            if name.is_empty() && value.is_empty() {
                continue;
            }
            let name: HeaderName = name.parse().map_err(|_| InvalidHeader)?;
            if name == AUTHORIZATION {
                return Err(InvalidHeader);
            }
            let value = HeaderValue::from_str(value).map_err(|_| InvalidHeader)?;
            headers.insert(name, value);
        }
        Ok(Self(headers))
    }
}

impl<S: BuildHasher + Default> From<Headers> for HashMap<String, String, S> {
    fn from(Headers(headers): Headers) -> Self {
        headers
            .iter()
            .map(|(name, value)| {
                let value = String::from_utf8_lossy(value.as_bytes());
                (name.to_string(), value.into_owned())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(name: &str, value: &str) -> HashMap<String, String> {
        HashMap::from([(name.to_owned(), value.to_owned())])
    }

    #[test]
    fn typed_headers_are_trimmed_and_empty_ones_left_out() {
        let headers = Headers::try_from(typed(" P-Access-Token ", " a:b ")).unwrap();
        assert_eq!(HashMap::from(headers), typed("p-access-token", "a:b"));
        assert_eq!(
            Headers::try_from(typed(" ", "")).unwrap(),
            Headers::default()
        );
    }

    #[test]
    fn invalid_and_reserved_headers_are_refused() {
        for (name, value) in [
            ("", "value"),
            ("two words", "value"),
            ("X-Token", "two\nlines"),
            ("authorization", "Basic x"),
        ] {
            assert!(Headers::try_from(typed(name, value)).is_err(), "{name}");
        }
    }
}
