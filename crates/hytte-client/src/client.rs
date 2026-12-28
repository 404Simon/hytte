use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use futures_util::future::try_join_all;
use hytte_api::{Language, LoginResponse, Sidebar, User};
use tokio::sync::watch;
use tokio::time::{sleep, timeout};

use crate::api::Api;
use crate::copy::{LocalCopy, Project};
use crate::error::{Error, Result};
use crate::preferences::DevicePreferences;
use crate::server::ServerAddress;
use crate::store::{Session, Store};

const USER_AGENT: &str = concat!("Hytte/", env!("CARGO_PKG_VERSION"));
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const SILENCE_TIMEOUT: Duration = Duration::from_secs(45);
const RETRY_AFTER: Duration = Duration::from_secs(5);

pub struct Client {
    http: reqwest::Client,
    store: Mutex<Store>,
    state: watch::Sender<State>,
    last_sync: tokio::sync::Mutex<Option<Instant>>,
}

#[derive(Clone, Debug)]
pub struct State {
    pub session: Option<Arc<Session>>,
    pub copy: Arc<LocalCopy>,
    pub preferences: Arc<DevicePreferences>,
    pub online: bool,
}

impl State {
    #[must_use]
    pub fn user(&self) -> Option<&User> {
        self.session.as_ref().map(|session| &session.user)
    }

    #[must_use]
    pub fn language(&self) -> Option<Language> {
        self.user().map(|user| user.language)
    }
}

impl Client {
    pub fn open(database: &Path) -> Result<Self> {
        let store = Store::open(database)?;
        let state = State {
            session: store.session()?.map(Arc::new),
            copy: Arc::new(store.load()?),
            preferences: Arc::new(store.preferences()?),
            online: true,
        };
        Ok(Self {
            http: http_client().map_err(Error::Offline)?,
            store: Mutex::new(store),
            state: watch::Sender::new(state),
            last_sync: tokio::sync::Mutex::new(None),
        })
    }

    #[must_use]
    pub fn state(&self) -> State {
        self.state.borrow().clone()
    }

    #[must_use]
    pub fn subscribe(&self) -> watch::Receiver<State> {
        self.state.subscribe()
    }

    #[must_use]
    pub fn visit(&self, server: ServerAddress) -> Api {
        Api::new(self.http.clone(), server, None)
    }

    pub fn api(&self) -> Result<Api> {
        let session = self.session()?;
        Ok(self.api_of(&session))
    }

    fn api_of(&self, session: &Session) -> Api {
        let token = Some(session.token.clone());
        Api::new(self.http.clone(), session.server.clone(), token)
    }

    fn session(&self) -> Result<Arc<Session>> {
        self.state.borrow().session.clone().ok_or(Error::LoggedOut)
    }

    fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub async fn start_session(
        &self,
        server: ServerAddress,
        LoginResponse { token, user }: LoginResponse,
    ) -> Result<()> {
        let token = token.ok_or(Error::LoggedOut)?;
        let session = Session {
            server,
            token,
            user,
        };
        self.store().start_session(&session)?;
        self.state.send_modify(|state| {
            state.session = Some(Arc::new(session));
            state.copy = Arc::default();
        });
        self.sync().await
    }

    pub async fn log_out(&self) -> Result<()> {
        let session = self.session()?;
        match self.api_of(&session).log_out().await {
            Err(error) if !error.is_unauthorized() => Err(error),
            _ => self.end_session(&session),
        }
    }

    fn end_session(&self, ended: &Session) -> Result<()> {
        self.store().end_session(ended)?;
        self.state.send_if_modified(|state| {
            let is_current = state.has_session(ended);
            if is_current {
                state.session = None;
                state.copy = Arc::default();
            }
            is_current
        });
        Ok(())
    }

    pub fn reload(&self) -> Result<()> {
        let store = self.store();
        let session = store.session()?;
        let preferences = store.preferences()?;
        let known = self.state();
        let same_session = match (&session, &known.session) {
            (Some(stored), Some(known)) => stored.token == known.token,
            (None, None) => true,
            _ => false,
        };
        if same_session && preferences == *known.preferences {
            return Ok(());
        }
        let copy = if same_session {
            known.copy
        } else {
            Arc::new(store.load()?)
        };
        drop(store);
        self.state.send_modify(|state| {
            if !same_session {
                state.session = session.map(Arc::new);
            }
            state.copy = copy;
            state.preferences = Arc::new(preferences);
        });
        Ok(())
    }

    pub fn change_preferences(&self, change: impl FnOnce(&mut DevicePreferences)) -> Result<()> {
        let mut preferences = DevicePreferences::clone(&self.state().preferences);
        change(&mut preferences);
        self.store().save_preferences(&preferences)?;
        self.state
            .send_modify(|state| state.preferences = Arc::new(preferences));
        Ok(())
    }

    pub async fn change<T>(&self, request: impl Future<Output = Result<T>>) -> Result<T> {
        let session = self.session()?;
        let answer = self.checked(&session, request.await)?;
        match self.sync().await {
            Ok(()) | Err(Error::Offline(_) | Error::Refused { .. }) => Ok(answer),
            Err(error) => Err(error),
        }
    }

    pub async fn arrange_sidebar(&self, change: impl FnOnce(&mut Sidebar)) -> Result<()> {
        let before = self.state().copy.sidebar.clone();
        let mut sidebar = before.clone();
        change(&mut sidebar);
        self.show_sidebar(sidebar.clone());
        let api = self.api()?;
        let arranged = self.change(api.arrange_sidebar(&sidebar)).await;
        if arranged.is_err() {
            self.show_sidebar(before);
        }
        arranged
    }

    fn show_sidebar(&self, sidebar: Sidebar) {
        self.state.send_modify(|state| {
            state.copy = Arc::new(LocalCopy {
                sidebar,
                ..LocalCopy::clone(&state.copy)
            });
        });
    }

    fn checked<T>(&self, session: &Session, answer: Result<T>) -> Result<T> {
        if answer.as_ref().is_err_and(Error::is_unauthorized) {
            self.end_session(session)?;
        }
        answer
    }

    pub async fn sync(&self) -> Result<()> {
        let requested = Instant::now();
        let mut last_sync = self.last_sync.lock().await;
        if last_sync.is_some_and(|started| started > requested) {
            return Ok(());
        }
        let started = Instant::now();
        let session = self.session()?;
        let pulled = self.checked(&session, self.pull(&session).await);
        *last_sync = pulled.is_ok().then_some(started);
        self.set_online(pulled.is_ok());
        pulled
    }

    fn set_online(&self, online: bool) {
        self.state
            .send_if_modified(|state| std::mem::replace(&mut state.online, online) != online);
    }

    async fn pull(&self, session: &Session) -> Result<()> {
        let api = self.api_of(session);
        let previous = self.state().copy;
        let (user, projects, inbox, sidebar) =
            tokio::try_join!(api.me(), api.projects(), api.inbox(), api.sidebar())?;
        let projects = try_join_all(
            projects
                .into_iter()
                .map(|project| update(&api, project, &previous)),
        )
        .await?;
        let next = LocalCopy {
            projects,
            inbox,
            sidebar,
        };
        let session = Session {
            user,
            ..session.clone()
        };
        self.store().save(&session, &previous, &next)?;
        self.state.send_if_modified(|state| {
            let is_current = state.has_session(&session);
            if is_current {
                state.session = Some(Arc::new(session));
                state.copy = Arc::new(next);
            }
            is_current
        });
        Ok(())
    }

    pub async fn keep_synced(&self) {
        let mut state = self.subscribe();
        loop {
            let session = state.borrow_and_update().session.clone();
            let Some(session) = session else {
                if state.changed().await.is_err() {
                    return;
                }
                continue;
            };
            let session_ends = async {
                while state.changed().await.is_ok() {
                    if !state.borrow().has_session(&session) {
                        return;
                    }
                }
            };
            tokio::select! {
                () = session_ends => {}
                () = self.listen(&session) => {
                    self.set_online(false);
                    sleep(RETRY_AFTER).await;
                }
            }
        }
    }

    async fn listen(&self, session: &Session) {
        let api = self.api_of(session);
        let Ok(mut updates) = self.checked(session, api.live().await) else {
            return;
        };
        let mut unfinished = Vec::new();
        while self.sync().await.is_ok() {
            loop {
                let Ok(Ok(Some(chunk))) = timeout(SILENCE_TIMEOUT, updates.chunk()).await else {
                    return;
                };
                unfinished.extend_from_slice(&chunk);
                if take_updates(&mut unfinished) {
                    break;
                }
            }
        }
    }
}

impl State {
    fn has_session(&self, session: &Session) -> bool {
        self.session
            .as_ref()
            .is_some_and(|current| current.token == session.token)
    }
}

async fn update(
    api: &Api,
    project: hytte_api::Project,
    previous: &LocalCopy,
) -> Result<Arc<Project>> {
    let known = previous.project(project.id);
    if let Some(known) = known
        && known.details.revision == project.revision
    {
        return Ok(if known.details == project {
            Arc::clone(known)
        } else {
            Arc::new(Project {
                details: project,
                ..Project::clone(known)
            })
        });
    }
    let since = known.map_or(0, |known| known.details.revision);
    let changes = api.changes(project.id, since).await?;
    Ok(Arc::new(Project::changed(
        project,
        known.map(AsRef::as_ref),
        changes,
    )))
}

fn take_updates(received: &mut Vec<u8>) -> bool {
    let Some(end) = received.iter().rposition(|byte| *byte == b'\n') else {
        return false;
    };
    let unfinished = received.split_off(end + 1);
    let lines = std::mem::replace(received, unfinished);
    lines
        .split(|byte| *byte == b'\n')
        .any(|line| line.starts_with(b"data:"))
}

fn http_client() -> reqwest::Result<reqwest::Client> {
    let builder = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(CONNECT_TIMEOUT);
    #[cfg(target_os = "android")]
    let builder = builder.tls_certs_only(
        webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .map(|certificate| reqwest::Certificate::from_der(certificate))
            .collect::<reqwest::Result<Vec<_>>>()?,
    );
    builder.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_complete_data_lines_are_updates() {
        let mut received = b": keep-alive\n\n".to_vec();
        assert!(!take_updates(&mut received));

        received.extend_from_slice(b"da");
        assert!(!take_updates(&mut received));

        received.extend_from_slice(b"ta: {}\n\n");
        assert!(take_updates(&mut received));
        assert!(!take_updates(&mut received));
    }
}
