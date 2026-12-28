use std::io;
use std::sync::Arc;

use hytte_client::{Client, LocalCopy, Result, State, Transport};
use interprocess::local_socket::ListenerOptions;
use interprocess::local_socket::tokio::{Listener, Stream};
use interprocess::local_socket::traits::tokio::Listener as _;
use serde_json::value::RawValue;
use tokio::io::{AsyncBufReadExt, BufReader, WriteHalf, split};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::sync::{Notify, watch};

use crate::place::Place;
use crate::protocol::{Envelope, Frame, Hello, Request, Update, VERSION, write_line};

pub struct Socket(Listener);

impl Socket {
    pub fn bind(place: &Place) -> io::Result<Self> {
        let options = ListenerOptions::new().name(place.socket()?);
        Ok(Self(options.try_overwrite(true).create_tokio()?))
    }

    pub async fn serve(self, client: Arc<Client>) -> io::Result<()> {
        let outdated = Arc::new(Notify::new());
        loop {
            tokio::select! {
                stream = self.0.accept() => {
                    let client = Arc::clone(&client);
                    let outdated = Arc::clone(&outdated);
                    let stream = stream?;
                    tokio::spawn(async move {
                        match converse(&client, stream).await {
                            Ok(End::Closed) => {}
                            Ok(End::OtherVersion) => outdated.notify_one(),
                            Err(error) => tracing::debug!("lost a connection: {error}"),
                        }
                    });
                }
                () = outdated.notified() => return Ok(()),
            }
        }
    }
}

enum End {
    Closed,
    OtherVersion,
}

async fn converse(client: &Arc<Client>, stream: Stream) -> io::Result<End> {
    let (receiver, mut sender) = split(stream);
    let mut lines = BufReader::new(receiver).lines();
    let Some(hello) = lines.next_line().await? else {
        return Ok(End::Closed);
    };
    let Hello { version } = serde_json::from_str(&hello)?;
    if version != VERSION {
        return Ok(End::OtherVersion);
    }

    let (replies, mut finished) = unbounded_channel();
    let mut states = client.subscribe();
    let mut known = Arc::default();
    write_state(&mut sender, &mut states, &mut known).await?;
    loop {
        tokio::select! {
            line = lines.next_line() => {
                let Some(line) = line? else {
                    return Ok(End::Closed);
                };
                answer(client, serde_json::from_str(&line)?, &replies);
            }
            Ok(()) = states.changed() => {
                write_state(&mut sender, &mut states, &mut known).await?;
            }
            Some(reply) = finished.recv() => {
                if states.has_changed().unwrap_or(false) {
                    write_state(&mut sender, &mut states, &mut known).await?;
                }
                write_line(&mut sender, &reply).await?;
            }
        }
    }
}

fn answer(client: &Arc<Client>, envelope: Envelope, replies: &UnboundedSender<Frame>) {
    let client = Arc::clone(client);
    let replies = replies.clone();
    tokio::spawn(async move {
        let answer = perform(&client, envelope.request).await;
        let reply = Frame::Reply {
            id: envelope.id,
            answer: answer.map_err(Into::into),
        };
        if replies.send(reply).is_err() {
            tracing::debug!("a program left before its answer was ready");
        }
    });
}

async fn perform(client: &Arc<Client>, request: Request) -> Result<Box<RawValue>> {
    match request {
        Request::Call(call) => return client.send(call).await,
        Request::FindServer { server, headers } => client.find_server(server, headers).await?,
        Request::LogIn {
            server,
            headers,
            request,
        } => client.log_in(server, headers, &request).await?,
        Request::LogOut => client.log_out().await?,
        Request::Sync => client.sync().await?,
        Request::SavePreferences(preferences) => client.save_preferences(preferences)?,
        Request::ArrangeSidebar(sidebar) => client.arrange_sidebar(sidebar).await?,
    }
    Ok(RawValue::NULL.to_owned())
}

async fn write_state(
    sender: &mut WriteHalf<Stream>,
    states: &mut watch::Receiver<State>,
    known: &mut Arc<LocalCopy>,
) -> io::Result<()> {
    let state = states.borrow_and_update().clone();
    let update = Update::between(known, &state);
    *known = state.copy;
    write_line(sender, &Frame::State(update)).await
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use interprocess::local_socket::traits::tokio::Stream as _;
    use tokio::time::timeout;

    use super::*;

    #[tokio::test]
    async fn the_daemon_ends_when_another_version_asks() {
        let folder = tempfile::tempdir().unwrap();
        let place = Place::new(folder.path().to_owned());
        let client = Arc::new(Client::open(&place.database()).unwrap());
        let serving = tokio::spawn(Socket::bind(&place).unwrap().serve(client));

        let mut newer = Stream::connect(place.socket().unwrap()).await.unwrap();
        let hello = Hello {
            version: "0.0.0".to_owned(),
        };
        write_line(&mut newer, &hello).await.unwrap();

        let served = timeout(Duration::from_secs(10), serving).await;
        served.unwrap().unwrap().unwrap();
    }
}
