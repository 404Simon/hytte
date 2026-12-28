use std::fs::File;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use hytte_client::{Client, own_zone};
use hytte_desktop_core::{Place, Socket, language_of};
use hytte_texts::Phrases;
use jiff::Timestamp;
use notify_rust::Notification;
use tokio::time::sleep;

const MINUTE: u64 = 60;

pub async fn run(place: &Place) -> anyhow::Result<()> {
    tracing_subscriber::fmt().without_time().init();
    place.create()?;
    let lock = File::create(place.lock())?;
    lock.try_lock().context("another daemon is running")?;
    let client = Arc::new(Client::open(&place.database())?);
    let socket = Socket::bind(place)?;
    tokio::select! {
        () = client.keep_synced() => Ok(()),
        result = socket.serve(Arc::clone(&client)) => Ok(result?),
        result = remind_every_minute(&client) => result,
    }
}

async fn remind_every_minute(client: &Client) -> anyhow::Result<()> {
    loop {
        let now = Timestamp::now();
        remind(client, now).await?;
        let into_minute = now.as_second().unsigned_abs() % MINUTE;
        sleep(Duration::from_secs(MINUTE - into_minute)).await;
    }
}

async fn remind(client: &Client, now: Timestamp) -> anyhow::Result<()> {
    let zone = own_zone();
    let phrases = Phrases::new(language_of(&client.state()));
    let today = zone.local(now).date();
    for reminder in client.take_due_reminders(now, &zone)? {
        let mut notification = Notification::new();
        notification
            .appname("Hytte")
            .icon("hytte")
            .summary(phrases.title(&reminder.occurrence))
            .body(&phrases.reminder_details(&reminder, today));
        let shown = tokio::task::spawn_blocking(move || notification.show()).await?;
        if let Err(error) = shown {
            tracing::warn!("show a reminder: {error}");
        }
    }
    Ok(())
}
