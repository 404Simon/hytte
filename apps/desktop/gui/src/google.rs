use hytte_client::types::{
    AccountId, AddCalendar, FinishLogin, GoogleAccount, GoogleCalendar, GoogleOverview,
};
use hytte_texts::fill;
use rune::{El, Tx, col, text};

use crate::action::Area;
use crate::confirm::Confirm;
use crate::pages::{link_row, soft};
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme::{self, Palette};
use crate::widgets::{DIALOG_WIDTH, Look, button, dialog, enabled, error_text, toggle};

pub const LOGIN: &str = "google-login";
pub const RETURN_PATH: &str = "/connect-google";
const FORBIDDEN: u16 = 403;
const NOT_FOUND: u16 = 404;
const BAD_GATEWAY: u16 = 502;

pub fn accounts(s: &State, p: &Palette, google: Option<&GoogleOverview>) -> El {
    let texts = &s.phrases.texts.google;
    let hint = if google.is_some_and(|google| !google.configured) {
        texts.not_configured
    } else {
        texts.text
    };
    let accounts = google.map_or(&[][..], |google| &google.accounts);
    let rows = accounts.iter().map(|account| {
        let id = account.id;
        let warning = account.expired.then_some(texts.expired);
        link_row(p, &format!("google-{id}"), &account.email, warning)
            .on_press(move |s: &mut State| s.open_google(id))
    });
    col()
        .w_full()
        .gap(8.0)
        .child(soft(p, hint).pb(8.0))
        .children(rows)
}

pub fn log_in(s: &mut State) {
    let Some(session) = s.data.session.clone() else {
        return;
    };
    let redirect = session.server.page(RETURN_PATH);
    let failed = s.phrases.texts.google.failed;
    s.run_once_then(
        LOGIN,
        &[(BAD_GATEWAY, failed)],
        async move |daemon| daemon.api().start_google_login(redirect).await,
        |s, login, tx| s.open_link(&login.url, tx),
    );
}

pub fn finish_login(s: &mut State, login: Option<FinishLogin>, tx: &mut Tx) {
    let texts = &s.phrases.texts.google;
    let Some(login) = login else {
        s.toast(texts.cancelled.to_owned(), tx);
        return;
    };
    s.run_once_then(
        LOGIN,
        &[
            (FORBIDDEN, texts.missing_access),
            (NOT_FOUND, texts.cancelled),
            (BAD_GATEWAY, texts.failed),
        ],
        async move |daemon| daemon.api().finish_google_login(&login).await,
        |s, account, _| s.open_google(account.id),
    );
}

pub fn view(scene: &Scene, id: AccountId, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = &s.phrases.texts.google;
    let remote = s.pages.last().map(|open| &open.remote);
    let accounts = remote.and_then(|remote| Some(&remote.google.as_ref()?.accounts));
    let account = accounts.and_then(|accounts| accounts.iter().find(|account| account.id == id));
    let calendars = remote
        .and_then(|remote| remote.google_calendars.as_ref())
        .filter(|(account, _)| *account == id)
        .map(|(_, calendars)| calendars.as_slice());
    let content = account.map(|account| settings(s, p, account, calendars));
    let content = col().w_full().children(content);
    let size = (DIALOG_WIDTH, height);
    dialog(p, texts.title, size, |s| s.dialog = None, content)
}

fn settings(
    s: &State,
    p: &Palette,
    account: &GoogleAccount,
    calendars: Option<&[GoogleCalendar]>,
) -> El {
    let texts = &s.phrases.texts.google;
    let id = account.id;
    let email = text(account.email.as_str())
        .font(theme::BODY_STRONG)
        .color(p.ink)
        .truncate();
    let content = if account.expired {
        let renew = button(p, "renew", texts.renew, Look::Primary);
        let renew = enabled(renew, !s.is_running(LOGIN)).on_press(log_in);
        col()
            .w_full()
            .gap(16.0)
            .child(error_text(p, texts.expired))
            .child(renew)
    } else {
        let calendars = calendars.unwrap_or_default();
        let calendars = calendars
            .iter()
            .map(|calendar| calendar_toggle(s, p, id, calendar));
        col()
            .w_full()
            .gap(4.0)
            .child(soft(p, texts.choose).pb(8.0))
            .children(calendars)
    };
    let shown = account.email.to_string();
    let disconnect = button(p, "disconnect", texts.disconnect, Look::Quiet)
        .w_full()
        .on_press(move |s: &mut State| {
            let texts = &s.phrases.texts.google;
            let title = fill(texts.disconnect_title, &[("email", &shown)]);
            let run = move |s: &mut State| {
                s.perform(
                    Area::Dialog,
                    &[],
                    async move |daemon| daemon.api().disconnect_google(id).await,
                    |_, (), _| {},
                );
            };
            s.dialog = Some(Confirm::open(
                title,
                texts.disconnect_text,
                texts.disconnect,
                run,
            ));
        });
    col()
        .w_full()
        .gap(20.0)
        .child(email)
        .child(content)
        .child(disconnect)
}

fn calendar_toggle(s: &State, p: &Palette, account: AccountId, calendar: &GoogleCalendar) -> El {
    let key = format!("google-calendar-{}", calendar.id);
    let shown = calendar.subscription_id;
    let is_changing = s.is_running(&key);
    let toggle = toggle(p, &key, &calendar.name, shown.is_some() != is_changing);
    let calendar_id = calendar.id.clone();
    enabled(toggle, !is_changing).on_press(move |s: &mut State| {
        let failed = s.phrases.texts.google.failed;
        let calendar_id = calendar_id.clone();
        s.run_once(&key, &[(BAD_GATEWAY, failed)], async move |daemon| {
            let api = daemon.api();
            if let Some(id) = shown {
                return api.delete_subscription(id).await;
            }
            let calendar = AddCalendar { calendar_id };
            let added = api.add_google_calendar(account, &calendar).await;
            added.map(drop)
        });
    })
}

impl State {
    pub fn open_google(&mut self, id: AccountId) {
        self.dialog = Some(Dialog::Google(id));
        self.load_page();
    }
}
