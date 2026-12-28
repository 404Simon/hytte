use reqwest::header::RETRY_AFTER;
use reqwest::{Response, StatusCode};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the server cannot be reached")]
    Offline(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("the server answered with status {status}")]
    Refused {
        status: u16,
        retry_after_seconds: Option<u64>,
    },
    #[error("the proxy in front of the server refused access, check the HTTP headers")]
    Gateway,
    #[error("no Hytte server answers at this address")]
    NoServer,
    #[error("nobody is logged in")]
    LoggedOut,
    #[error("the server sent an answer that this version cannot read")]
    Unreadable(#[source] serde_json::Error),
    #[error("the event no longer exists")]
    Gone,
    #[error("the local copy cannot be used")]
    Storage(#[from] rusqlite::Error),
    #[error("{0}")]
    Daemon(String),
    #[error("the event cannot be repeated this way")]
    Schedule(#[from] hytte_core::InvalidSchedule),
    #[error("the end is before the start")]
    Span(#[from] hytte_core::InvalidSpan),
    #[error("these days are too far away")]
    Range(#[from] hytte_core::InvalidRange),
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Offline(error.into())
    }
}

impl Error {
    pub(crate) fn refused(response: &Response) -> Self {
        Self::Refused {
            status: response.status().as_u16(),
            retry_after_seconds: response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|seconds| seconds.to_str().ok()?.parse().ok()),
        }
    }

    #[must_use]
    pub const fn status(&self) -> Option<u16> {
        match self {
            Self::Refused { status, .. } => Some(*status),
            Self::Offline(_)
            | Self::Gateway
            | Self::NoServer
            | Self::LoggedOut
            | Self::Unreadable(_)
            | Self::Gone
            | Self::Storage(_)
            | Self::Daemon(_)
            | Self::Schedule(_)
            | Self::Span(_)
            | Self::Range(_) => None,
        }
    }

    pub(crate) fn is_unauthorized(&self) -> bool {
        self.status() == Some(StatusCode::UNAUTHORIZED.as_u16())
    }
}
