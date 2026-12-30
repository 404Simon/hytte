mod add;
mod daemon;
mod import;
mod list;
mod login;

use std::path::PathBuf;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use hytte_client::{Error, State, own_zone};
use hytte_desktop_core::{Daemon, Place, language_of};
use hytte_texts::Phrases;
use jiff::Timestamp;

use crate::list::Output;

/// Your Hytte calendars on the command line
#[derive(Parser)]
#[command(name = "hytte", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Keep the calendars up to date and show reminders
    Daemon,
    /// Open the events of calendar files (.ics) in the window to add them
    Import {
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    #[command(flatten)]
    Ask(Ask),
}

#[derive(Subcommand)]
enum Ask {
    /// Log in to a server, for example hytte.example.org
    Login {
        server: String,
        #[arg(long)]
        email: Option<String>,
        /// Send an HTTP header with every request, for example 'P-Access-Token: secret'
        #[arg(short = 'H', long = "header", value_name = "NAME: VALUE", value_parser = login::parse_header)]
        headers: Vec<(String, String)>,
    },
    /// Log out and remove the copy of your calendars from this computer
    Logout,
    /// List the coming events
    Agenda {
        #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(i32).range(1..=366))]
        days: i32,
        #[command(flatten)]
        output: Output,
    },
    /// Show the next event
    Next {
        #[command(flatten)]
        output: Output,
    },
    /// Find events by title, place, notes, calendar or project
    Search {
        text: String,
        #[command(flatten)]
        output: Output,
    },
    /// Add an event, for example "Coffee with Mira fri 15:00"
    Add {
        sentence: String,
        #[arg(long)]
        calendar: Option<String>,
    },
    /// Load the newest changes. The daemon does this on its own
    Sync,
}

#[tokio::main(worker_threads = 2)]
async fn main() -> anyhow::Result<()> {
    let Cli { command } = Cli::parse();
    let place = Place::find()?;
    match command {
        Command::Daemon => daemon::run(&place).await,
        Command::Import { files } => import::open(&files),
        Command::Ask(ask) => answer(ask, &Daemon::connect_or_start(&place).await?).await,
    }
}

async fn answer(ask: Ask, daemon: &Arc<Daemon>) -> anyhow::Result<()> {
    let state = daemon.state();
    let phrases = Phrases::new(language_of(&state));
    let zone = own_zone();
    let now = zone.local(Timestamp::now());
    match ask {
        Ask::Login {
            server,
            email,
            headers,
        } => login::log_in(daemon, &server, headers, email).await,
        Ask::Logout => Ok(daemon.log_out().await?),
        Ask::Agenda { days, output } => {
            let found = list::agenda(logged_in(&state)?, now, days, &zone)?;
            list::print(&found, &phrases, now.date(), output)
        }
        Ask::Next { output } => {
            let found = list::next(logged_in(&state)?, now, &zone)?;
            list::print(found.as_slice(), &phrases, now.date(), output)
        }
        Ask::Search { text, output } => {
            let found = list::search(logged_in(&state)?, &text, &phrases, now, &zone);
            list::print(&found, &phrases, now.date(), output)
        }
        Ask::Add { sentence, calendar } => {
            add::add(daemon, &sentence, calendar.as_deref(), &phrases, now, &zone).await
        }
        Ask::Sync => Ok(daemon.sync().await?),
    }
}

fn logged_in(state: &State) -> hytte_client::Result<&State> {
    state.user().map(|_| state).ok_or(Error::LoggedOut)
}
