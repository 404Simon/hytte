use std::time::Duration;

use axum::http::StatusCode;
use axum::http::header::RETRY_AFTER;
use axum::response::{IntoResponse, Response};

use crate::auth::limit::Blocked;
use crate::users::InsertError;

pub enum ApiError {
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    NotAMember,
    TooManyRequests { retry_after: Duration },
    MailDisabled,
    MailFailed(anyhow::Error),
    AddressUnreachable,
    NotACalendar,
    CalendarTooLarge,
    GoogleDisabled,
    GoogleFailed(anyhow::Error),
    Internal(anyhow::Error),
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        Self::Internal(error)
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(error.into())
    }
}

impl From<Blocked> for ApiError {
    fn from(Blocked { retry_after }: Blocked) -> Self {
        Self::TooManyRequests { retry_after }
    }
}

impl From<InsertError> for ApiError {
    fn from(error: InsertError) -> Self {
        match error {
            InsertError::EmailTaken => Self::Conflict,
            InsertError::Database(error) => error.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED.into_response(),
            Self::Forbidden => StatusCode::FORBIDDEN.into_response(),
            Self::NotFound => StatusCode::NOT_FOUND.into_response(),
            Self::Conflict => StatusCode::CONFLICT.into_response(),
            Self::NotAMember | Self::NotACalendar => {
                StatusCode::UNPROCESSABLE_ENTITY.into_response()
            }
            Self::CalendarTooLarge => StatusCode::PAYLOAD_TOO_LARGE.into_response(),
            Self::AddressUnreachable => StatusCode::BAD_GATEWAY.into_response(),
            Self::TooManyRequests { retry_after } => {
                let seconds = retry_after.as_secs() + 1;
                (StatusCode::TOO_MANY_REQUESTS, [(RETRY_AFTER, seconds)]).into_response()
            }
            Self::MailDisabled | Self::GoogleDisabled => {
                StatusCode::NOT_IMPLEMENTED.into_response()
            }
            Self::MailFailed(error) => {
                tracing::error!("send email: {error:#}");
                StatusCode::BAD_GATEWAY.into_response()
            }
            Self::GoogleFailed(error) => {
                tracing::error!("ask Google: {error:#}");
                StatusCode::BAD_GATEWAY.into_response()
            }
            Self::Internal(error) => {
                tracing::error!("{error:#}");
                if is_disk_full(&error) {
                    StatusCode::INSUFFICIENT_STORAGE.into_response()
                } else {
                    StatusCode::INTERNAL_SERVER_ERROR.into_response()
                }
            }
        }
    }
}

fn is_disk_full(error: &anyhow::Error) -> bool {
    const SQLITE_FULL: &str = "13";

    error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<sqlx::Error>())
        .filter_map(sqlx::Error::as_database_error)
        .any(|error| error.code().as_deref() == Some(SQLITE_FULL))
}

#[cfg(test)]
mod tests {
    use anyhow::Context;
    use sqlx::{Connection, SqliteConnection, raw_sql};

    use super::*;

    #[tokio::test]
    async fn a_full_disk_has_its_own_answer() {
        let mut db = SqliteConnection::connect("sqlite::memory:").await.unwrap();
        let limit = "CREATE TABLE notes (text BLOB); PRAGMA max_page_count = 2";
        raw_sql(limit).execute(&mut db).await.unwrap();
        let mut status_of = async |statement: &'static str| {
            let error = raw_sql(statement).execute(&mut db).await.unwrap_err();
            let error = Err::<(), _>(error).context("save").unwrap_err();
            ApiError::from(error).into_response().status()
        };
        assert_eq!(
            status_of("INSERT INTO notes VALUES (zeroblob(100000))").await,
            StatusCode::INSUFFICIENT_STORAGE
        );
        assert_eq!(
            status_of("INSERT INTO missing VALUES (1)").await,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
