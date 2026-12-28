use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use anyhow::{Context, bail};
use futures_util::future::BoxFuture;
use hytte_client::types::{LoginRequest, Sidebar};
use hytte_client::{
    Api, Call, DevicePreferences, Error, LocalCopy, Result, ServerAddress, State, Transport,
};
use interprocess::local_socket::tokio::Stream;
use interprocess::local_socket::traits::tokio::Stream as _;
use serde_json::value::RawValue;
use tokio::io::{AsyncBufReadExt, BufReader, Lines, ReadHalf, WriteHalf, split};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::{oneshot, watch};
use tokio::time::{sleep, timeout};

use crate::place::Place;
use crate::protocol::{Envelope, Failure, Frame, Hello, Request, VERSION, write_line};

const START_TIMEOUT: Duration = Duration::from_secs(5);
const START_POLL: Duration = Duration::from_millis(10);

type Answer = Result<Box<RawValue>, Failure>;
type Waiting = HashMap<u64, oneshot::Sender<Answer>>;

pub struct Daemon {
    requests: UnboundedSender<Envelope>,
    waiting: Arc<Mutex<Waiting>>,
    next_id: AtomicU64,
    state: watch::Receiver<State>,
}

impl Daemon {
    pub async fn connect_or_start(place: &Place) -> anyhow::Result<Arc<Self>> {
        if let Ok(stream) = open(place).await
            && let Some(daemon) = Self::over(stream).await?
        {
            return Ok(daemon);
        }
        start()?;
        let stream = timeout(START_TIMEOUT, wait_for(place))
            .await
            .context("the daemon did not start")??;
        match Self::over(stream).await? {
            Some(daemon) => Ok(daemon),
            None => bail!("the daemon has another version, start this program again"),
        }
    }

    async fn over(stream: Stream) -> anyhow::Result<Option<Arc<Self>>> {
        let (receiver, mut sender) = split(stream);
        let mut frames = BufReader::new(receiver).lines();
        let hello = Hello {
            version: VERSION.to_owned(),
        };
        write_line(&mut sender, &hello).await?;
        let Some(first) = frames.next_line().await? else {
            return Ok(None);
        };
        let Frame::State(update) = serde_json::from_str(&first)? else {
            bail!("the daemon sent an unexpected answer");
        };
        let (states, state) = watch::channel(update.apply(&LocalCopy::default()));
        let (requests, outgoing) = unbounded_channel();
        let waiting = Arc::default();
        let answered = Arc::clone(&waiting);
        tokio::spawn(converse(frames, sender, outgoing, states, answered));
        Ok(Some(Arc::new(Self {
            requests,
            waiting,
            next_id: AtomicU64::new(0),
            state,
        })))
    }

    #[must_use]
    pub fn state(&self) -> State {
        self.state.borrow().clone()
    }

    #[must_use]
    pub fn subscribe(&self) -> watch::Receiver<State> {
        self.state.clone()
    }

    #[must_use]
    pub fn api(self: &Arc<Self>) -> Api {
        Api::new(Arc::<Self>::clone(self))
    }

    pub async fn log_in(&self, server: ServerAddress, request: LoginRequest) -> Result<()> {
        self.tell(Request::LogIn { server, request }).await
    }

    pub async fn log_out(&self) -> Result<()> {
        self.tell(Request::LogOut).await
    }

    pub async fn sync(&self) -> Result<()> {
        self.tell(Request::Sync).await
    }

    pub async fn save_preferences(&self, preferences: DevicePreferences) -> Result<()> {
        self.tell(Request::SavePreferences(preferences)).await
    }

    pub async fn arrange_sidebar(&self, sidebar: Sidebar) -> Result<()> {
        self.tell(Request::ArrangeSidebar(sidebar)).await
    }

    async fn tell(&self, request: Request) -> Result<()> {
        self.request(request).await.map(drop)
    }

    async fn request(&self, request: Request) -> Result<Box<RawValue>> {
        let lost = || Error::Daemon("the daemon stopped".to_owned());
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (sender, answer) = oneshot::channel();
        lock(&self.waiting).insert(id, sender);
        let sent = self.requests.send(Envelope { id, request });
        if sent.is_err() {
            lock(&self.waiting).remove(&id);
            return Err(lost());
        }
        Ok(answer.await.map_err(|_| lost())??)
    }
}

impl Transport for Daemon {
    fn send(&self, call: Call) -> BoxFuture<'_, Result<Box<RawValue>>> {
        Box::pin(self.request(Request::Call(call)))
    }
}

async fn converse(
    mut frames: Lines<BufReader<ReadHalf<Stream>>>,
    mut sender: WriteHalf<Stream>,
    mut outgoing: UnboundedReceiver<Envelope>,
    states: watch::Sender<State>,
    waiting: Arc<Mutex<Waiting>>,
) {
    let ended: io::Result<()> = async {
        loop {
            tokio::select! {
                line = frames.next_line() => {
                    let Some(line) = line? else {
                        return Ok(());
                    };
                    receive(serde_json::from_str(&line)?, &states, &waiting);
                }
                envelope = outgoing.recv() => {
                    let Some(envelope) = envelope else {
                        return Ok(());
                    };
                    write_line(&mut sender, &envelope).await?;
                }
            }
        }
    }
    .await;
    if let Err(error) = ended {
        tracing::error!("lost the daemon: {error}");
    }
    drop(outgoing);
    lock(&waiting).clear();
}

fn receive(frame: Frame, states: &watch::Sender<State>, waiting: &Mutex<Waiting>) {
    match frame {
        Frame::State(update) => states.send_modify(|state| *state = update.apply(&state.copy)),
        Frame::Reply { id, answer } => {
            let asked = lock(waiting).remove(&id);
            if let Some(Err(_)) = asked.map(|asked| asked.send(answer)) {
                tracing::debug!("nobody waits for this answer anymore");
            }
        }
    }
}

fn lock(waiting: &Mutex<Waiting>) -> MutexGuard<'_, Waiting> {
    waiting.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn open(place: &Place) -> io::Result<Stream> {
    Stream::connect(place.socket()?).await
}

async fn wait_for(place: &Place) -> io::Result<Stream> {
    loop {
        match open(place).await {
            Ok(stream) => return Ok(stream),
            Err(_) => sleep(START_POLL).await,
        }
    }
}

fn start() -> anyhow::Result<()> {
    let mut command = Command::new(program()?);
    command
        .arg("daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command.spawn().context("start the hytte daemon")?;
    Ok(())
}

fn program() -> io::Result<PathBuf> {
    let name = format!("hytte{}", std::env::consts::EXE_SUFFIX);
    let sibling = std::env::current_exe()?.with_file_name(&name);
    Ok(if sibling.exists() {
        sibling
    } else {
        name.into()
    })
}
