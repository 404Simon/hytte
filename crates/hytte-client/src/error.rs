use reqwest::header::RETRY_AFTER;
use reqwest::{Response, StatusCode};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the server cannot be reached")]
    Offline(#[source] reqwest::Error),
    #[error("the server answered with status {status}")]
    Refused {
        status: StatusCode,
        retry_after_seconds: Option<u64>,
    },
    #[error("nobody is logged in")]
    LoggedOut,
    #[error("the server sent an answer that this version cannot read")]
    Unreadable(#[source] serde_json::Error),
    #[error("the local copy cannot be used")]
    Storage(#[from] rusqlite::Error),
    #[error("the event cannot be repeated this way")]
    Schedule(#[from] hytte_core::InvalidSchedule),
    #[error("the end is before the start")]
    Span(#[from] hytte_core::InvalidSpan),
}

impl Error {
    pub(crate) fn refused(response: &Response) -> Self {
        Self::Refused {
            status: response.status(),
            retry_after_seconds: response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|seconds| seconds.to_str().ok()?.parse().ok()),
        }
    }

    #[must_use]
    pub const fn status(&self) -> Option<StatusCode> {
        match self {
            Self::Refused { status, .. } => Some(*status),
            Self::Offline(_)
            | Self::LoggedOut
            | Self::Unreadable(_)
            | Self::Storage(_)
            | Self::Schedule(_)
            | Self::Span(_) => None,
        }
    }

    pub(crate) fn is_unauthorized(&self) -> bool {
        self.status() == Some(StatusCode::UNAUTHORIZED)
    }
}
