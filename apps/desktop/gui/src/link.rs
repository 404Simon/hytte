use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use hytte_client::Result;
use hytte_desktop_core::{Daemon, Place};
use rune::{AppHandle, Tx};
use tokio::runtime::Runtime;
use tokio::time::sleep;

use crate::state::State;

const RETRY_AFTER: Duration = Duration::from_secs(5);

pub struct Link {
    runtime: Runtime,
    place: Place,
    daemon: Arc<Mutex<Arc<Daemon>>>,
    handle: AppHandle<State>,
}

impl Link {
    pub fn new(
        runtime: Runtime,
        place: Place,
        daemon: Arc<Daemon>,
        handle: AppHandle<State>,
    ) -> Self {
        Self {
            runtime,
            place,
            daemon: Arc::new(Mutex::new(daemon)),
            handle,
        }
    }

    pub fn daemon(&self) -> Arc<Daemon> {
        current(&self.daemon)
    }

    pub fn follow(&self) {
        let place = self.place.clone();
        let shared = Arc::clone(&self.daemon);
        let handle = self.handle.clone();
        self.runtime.spawn(async move {
            loop {
                let mut states = current(&shared).subscribe();
                while states.changed().await.is_ok() {
                    let data = states.borrow_and_update().clone();
                    handle.update(move |s, _| s.receive(data));
                }
                let daemon = reconnect(&place, &handle).await;
                let data = daemon.state();
                *shared.lock().unwrap_or_else(PoisonError::into_inner) = daemon;
                handle.update(move |s, _| s.receive(data));
            }
        });
    }

    pub fn run<T, Work>(
        &self,
        work: impl FnOnce(Arc<Daemon>) -> Work,
        done: impl FnOnce(&mut State, Result<T>, &mut Tx) + Send + 'static,
    ) where
        T: Send + 'static,
        Work: Future<Output = Result<T>> + Send + 'static,
    {
        let work = work(self.daemon());
        let handle = self.handle.clone();
        self.runtime.spawn(async move {
            let result = work.await;
            handle.update(move |s, tx| done(s, result, tx));
        });
    }
}

fn current(daemon: &Mutex<Arc<Daemon>>) -> Arc<Daemon> {
    let daemon = daemon.lock().unwrap_or_else(PoisonError::into_inner);
    Arc::clone(&daemon)
}

async fn reconnect(place: &Place, handle: &AppHandle<State>) -> Arc<Daemon> {
    loop {
        match Daemon::connect_or_start(place).await {
            Ok(daemon) => return daemon,
            Err(error) => handle.update(move |s, tx| s.toast(format!("{error:#}"), tx)),
        }
        sleep(RETRY_AFTER).await;
    }
}
