use std::io;
use std::sync::Arc;

use hytte_client::types::{Inbox, LoginRequest, ProjectId, Sidebar};
use hytte_client::{
    Call, DevicePreferences, Error, Headers, LocalCopy, Project, Result, ServerAddress, Session,
    State,
};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use tokio::io::{AsyncWrite, AsyncWriteExt};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub async fn write_line(
    sender: &mut (impl AsyncWrite + Unpin),
    message: &impl Serialize,
) -> io::Result<()> {
    let mut line = serde_json::to_vec(message)?;
    line.push(b'\n');
    sender.write_all(&line).await
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Hello {
    pub version: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Envelope {
    pub id: u64,
    pub request: Request,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Request {
    Call(Call),
    FindServer {
        server: ServerAddress,
        headers: Headers,
    },
    LogIn {
        server: ServerAddress,
        headers: Headers,
        request: LoginRequest,
    },
    LogOut,
    Sync,
    SavePreferences(DevicePreferences),
    ArrangeSidebar(Sidebar),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Frame {
    State(Update),
    Reply {
        id: u64,
        answer: Result<Box<RawValue>, Failure>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Failure {
    Offline(String),
    Gateway,
    NoServer,
    Refused {
        status: u16,
        retry_after_seconds: Option<u64>,
    },
    LoggedOut,
    Daemon(String),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Offline(cause) => Self::Offline(cause.to_string()),
            Error::Gateway => Self::Gateway,
            Error::NoServer => Self::NoServer,
            Error::Refused {
                status,
                retry_after_seconds,
            } => Self::Refused {
                status,
                retry_after_seconds,
            },
            Error::LoggedOut => Self::LoggedOut,
            Error::Gone
            | Error::Unreadable(_)
            | Error::Storage(_)
            | Error::Daemon(_)
            | Error::Schedule(_)
            | Error::Span(_)
            | Error::Range(_) => Self::Daemon(error.to_string()),
        }
    }
}

impl From<Failure> for Error {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Offline(cause) => Self::Offline(cause.into()),
            Failure::Gateway => Self::Gateway,
            Failure::NoServer => Self::NoServer,
            Failure::Refused {
                status,
                retry_after_seconds,
            } => Self::Refused {
                status,
                retry_after_seconds,
            },
            Failure::LoggedOut => Self::LoggedOut,
            Failure::Daemon(message) => Self::Daemon(message),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Update {
    session: Option<Arc<Session>>,
    preferences: Arc<DevicePreferences>,
    online: bool,
    inbox: Inbox,
    sidebar: Sidebar,
    projects: Vec<Part>,
}

#[derive(Debug, Serialize, Deserialize)]
enum Part {
    Known(ProjectId),
    New(Arc<Project>),
}

impl Update {
    pub fn between(known: &LocalCopy, next: &State) -> Self {
        let copy = &next.copy;
        let projects = copy.projects.iter().map(|project| {
            let known = known.project(project.id());
            if known.is_some_and(|known| Arc::ptr_eq(known, project)) {
                Part::Known(project.id())
            } else {
                Part::New(Arc::clone(project))
            }
        });
        Self {
            session: next.session.clone(),
            preferences: Arc::clone(&next.preferences),
            online: next.online,
            inbox: copy.inbox.clone(),
            sidebar: copy.sidebar.clone(),
            projects: projects.collect(),
        }
    }

    pub fn apply(self, known: &LocalCopy) -> State {
        let projects = self.projects.into_iter().filter_map(|part| match part {
            Part::Known(id) => known.project(id).cloned(),
            Part::New(project) => Some(project),
        });
        State {
            session: self.session,
            preferences: self.preferences,
            online: self.online,
            copy: Arc::new(LocalCopy {
                projects: projects.collect(),
                inbox: self.inbox,
                sidebar: self.sidebar,
            }),
        }
    }
}
