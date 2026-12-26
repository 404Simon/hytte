use std::str::FromStr;

use url::Url;

#[derive(Clone)]
pub struct PublicUrl(Url);

#[derive(Debug, thiserror::Error)]
pub enum InvalidPublicUrl {
    #[error(transparent)]
    Url(#[from] url::ParseError),
    #[error("it must start with https:// or http://")]
    Scheme,
}

impl FromStr for PublicUrl {
    type Err = InvalidPublicUrl;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut url = Url::parse(value)?;
        if !matches!(url.scheme(), "https" | "http") {
            return Err(InvalidPublicUrl::Scheme);
        }
        url.set_path(&format!("{}/", url.path().trim_end_matches('/')));
        Ok(Self(url))
    }
}

impl PublicUrl {
    pub fn home(&self) -> String {
        self.0.to_string()
    }

    pub fn invite(&self, token: &str) -> String {
        format!("{}invite#{token}", self.0)
    }

    pub fn password_reset(&self, token: &str) -> String {
        format!("{}reset-password#{token}", self.0)
    }
}
