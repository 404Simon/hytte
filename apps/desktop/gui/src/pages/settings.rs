use hytte_client::Theme;
use hytte_client::types::{ChangePassword, ChangeProfile, Language, NewPassword, Role};
use rune::{El, Tx, col, row, text};

use super::{OpenPage, Page, page_link, section, soft};
use crate::action::Area;
use crate::form::{self, Input, Kind};
use crate::icons::Icon;
use crate::state::{Dialog, State};
use crate::theme::{self, Palette};
use crate::widgets::{Look, button, choice, enabled, labelled, round_button, toggle};
use crate::{google, new_project, subscriptions};

const FORBIDDEN: u16 = 403;
const LANGUAGES: [(Language, &str); 2] = [(Language::De, "Deutsch"), (Language::En, "English")];

pub fn load(s: &State) {
    s.fetch(
        async |daemon| daemon.api().subscriptions().await,
        |remote, subscriptions| remote.subscriptions = subscriptions,
    );
    s.fetch(
        async |daemon| daemon.api().google().await,
        |remote, google| remote.google = Some(google),
    );
    if let Some(Dialog::Google(id)) = s.dialog {
        s.fetch(
            async move |daemon| daemon.api().google_calendars(id).await,
            move |remote, calendars| remote.google_calendars = Some((id, calendars)),
        );
    }
}

pub fn columns(s: &State, p: &Palette, open: &OpenPage) -> [El; 2] {
    let texts = s.phrases.texts;
    let is_admin = s.data.user().is_some_and(|user| user.role == Role::Admin);
    let admin = is_admin.then(|| {
        let link = page_link(p, Page::Admin, texts.admin.open);
        section(p, texts.admin.title, None, link)
    });
    let left = col()
        .children(account(s, p))
        .child(looks(s, p))
        .child(section(p, texts.reminders.title, None, reminders(s, p)));
    let right = col()
        .child(section(p, texts.projects.title, None, projects(s, p)))
        .child(google_accounts(s, p, open))
        .child(subscribed(s, p, open))
        .children(admin)
        .child(section(
            p,
            texts.settings.change_password,
            None,
            password(s, p, open),
        ));
    [left, right]
}

fn account(s: &State, p: &Palette) -> Option<El> {
    const KEY: &str = "log-out";
    let user = s.data.user()?;
    let log_out = button(p, KEY, s.phrases.texts.account.log_out, Look::Quiet);
    let log_out = enabled(log_out, !s.is_running(KEY)).on_press(|s: &mut State| {
        s.run_once(KEY, &[], async |daemon| daemon.log_out().await);
    });
    let line = |content: &str, font, color| text(content).font(font).color(color).truncate();
    Some(
        row()
            .w_full()
            .gap(16.0)
            .items_center()
            .child(
                col()
                    .grow(1.0)
                    .w(0.0)
                    .child(line(&user.name, theme::BODY_BOLD, p.ink))
                    .child(line(&user.email, theme::BODY, p.soft)),
            )
            .child(log_out),
    )
}

fn looks(s: &State, p: &Palette) -> El {
    let texts = &s.phrases.texts.settings;
    let languages = LANGUAGES.map(|(language, name)| (name, language == s.phrases.language));
    let language = choice(
        p,
        "language",
        texts.language,
        &languages,
        |s: &mut State, index| {
            if let Some((language, _)) = LANGUAGES.get(index) {
                let profile = ChangeProfile {
                    language: *language,
                };
                s.run_once("language", &[], async move |daemon| {
                    daemon.api().change_profile(&profile).await
                });
            }
        },
    );
    let themes = [
        (Theme::System, texts.themes.system),
        (Theme::Light, texts.themes.light),
        (Theme::Dark, texts.themes.dark),
    ];
    let options = themes.map(|(theme, name)| (name, theme == s.data.preferences.theme));
    let appearance = choice(
        p,
        "appearance",
        texts.appearance,
        &options,
        move |s: &mut State, index| {
            if let Some((theme, _)) = themes.get(index) {
                s.change_preferences(|device| device.theme = *theme);
            }
        },
    );
    col()
        .w_full()
        .gap(20.0)
        .child(labelled(p, texts.language, language))
        .child(labelled(p, texts.appearance, appearance))
}

fn reminders(s: &State, p: &Palette) -> El {
    let texts = &s.phrases.texts.reminders;
    let is_on = s.data.preferences.reminders;
    let switch = toggle(p, "reminders", texts.on_this_device, is_on)
        .on_press(move |s: &mut State| s.change_preferences(|device| device.reminders = !is_on));
    col().w_full().child(switch).child(soft(p, texts.r#where))
}

fn google_accounts(s: &State, p: &Palette, open: &OpenPage) -> El {
    let texts = &s.phrases.texts.google;
    let google = open.remote.google.as_ref();
    let connect = google.is_some_and(|google| google.configured).then(|| {
        let connect = round_button(p, google::LOGIN, Icon::Plus, texts.connect, p.hover);
        enabled(connect, !s.is_running(google::LOGIN)).on_press(google::log_in)
    });
    section(p, texts.title, connect, google::accounts(s, p, google))
}

fn subscribed(s: &State, p: &Palette, open: &OpenPage) -> El {
    let texts = &s.phrases.texts.subscriptions;
    let create = round_button(p, "subscribe", Icon::Plus, texts.create, p.hover)
        .on_press(subscriptions::subscribe);
    let list = subscriptions::list(s, p, &open.remote.subscriptions);
    section(p, texts.title, Some(create), list)
}

fn projects(s: &State, p: &Palette) -> El {
    let projects = s.data.copy.sorted_projects();
    let links = projects.iter().map(|project| {
        let page = Page::Project(project.id());
        page_link(p, page, s.phrases.project_name(project))
    });
    col()
        .w_full()
        .gap(8.0)
        .children(links)
        .child(new_project::button(s, p).key("settings-new-project"))
}

fn password(s: &State, p: &Palette, open: &OpenPage) -> El {
    let texts = s.phrases.texts;
    let inputs = [
        Input::new(texts.settings.current_password, Kind::Secret).concealed(texts.common.reveal),
        Input::new(texts.account.new_password, Kind::NewPassword)
            .hint(texts.account.password_hint)
            .concealed(texts.common.reveal),
    ];
    let label = texts.account.save_password;
    let form = form::view(
        p,
        &open.form,
        Area::Page,
        &inputs,
        None,
        label,
        change_password,
    );
    let done = open
        .form
        .action
        .done
        .then(|| soft(p, texts.settings.password_changed).role("status"));
    col().w_full().gap(16.0).child(form).children(done)
}

fn change_password(s: &mut State, _: &mut Tx) {
    let values = s.pages.last().and_then(|open| open.form.values());
    let Some([current_password, new_password]) = values else {
        return;
    };
    let change = ChangePassword {
        current_password,
        new_password: NewPassword(new_password),
    };
    let wrong = s.phrases.texts.settings.wrong_password;
    s.perform(
        Area::Page,
        &[(FORBIDDEN, wrong)],
        async move |daemon| daemon.api().change_password(&change).await,
        |s, (), _| {
            if let Some(open) = s.pages.last_mut() {
                open.form.clear();
            }
        },
    );
}
