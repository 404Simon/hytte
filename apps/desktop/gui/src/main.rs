#![forbid(unsafe_code)]

mod action;
mod answers;
mod calendar;
mod calendar_dialog;
mod color_field;
mod confirm;
mod days;
mod delete;
mod destination;
mod editor;
mod event_sheet;
mod form;
mod google;
mod icons;
mod invite;
mod invite_person;
mod keys;
mod landscape;
mod link;
mod login;
mod logo;
mod month_grid;
mod new_project;
mod order;
mod pages;
mod popup;
mod reminders;
mod search;
mod shared_link;
mod shell;
mod sidebar;
mod state;
mod subscriptions;
mod theme;
mod widgets;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use hytte_desktop_core::{Daemon, Place};
use rune::{App, AppSpec};
use tokio::runtime::Runtime;

use link::Link;
use state::State;

const APP_ID: &str = "hytte";
const FIGTREE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/figtree.ttf"));
const SOFIA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sofia.ttf"));
const SIZE: (f32, f32) = (1440.0, 900.0);
const MIN_SIZE: (f32, f32) = (760.0, 560.0);

fn main() -> anyhow::Result<()> {
    rune::url_schemes([hytte_client::SCHEME]);
    if !rune::single_instance(APP_ID) {
        return Ok(());
    }
    let runtime = Runtime::new()?;
    let place = Place::find()?;
    let daemon = runtime.block_on(Daemon::connect_or_start(&place))?;
    app(runtime, place, daemon).run();
    Ok(())
}

fn app(runtime: Runtime, place: Place, daemon: Arc<Daemon>) -> App<State> {
    let mut spec = AppSpec::without_init("Hytte", SIZE, shell::view);
    spec.min_size = Some(MIN_SIZE);
    spec.fonts = &[FIGTREE, SOFIA];
    spec.families = ("Figtree", "ui-monospace");
    spec.poll = Some(State::poll);
    spec.setup = Some(|state, _| state.link().follow());
    let app = App::new(spec);
    let link = Link::new(runtime, place, daemon, app.handle());
    app.init(move || State::new(link))
        .app_id(APP_ID)
        .on_open_url(destination::open)
        .on_key_capture(keys::capture)
}
