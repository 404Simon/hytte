use hytte_client::types::{ChangeRole, GoogleClient, Invite, ProjectId, Role, Settings, User};
use hytte_texts::{Texts, fill};
use jiff::Timestamp;
use rune::{El, Tx, col, row, text};

use super::{OpenPage, Page, page_link, person, project, section, soft};
use crate::action::Area;
use crate::confirm::Confirm;
use crate::form::{self, Form, Input, Kind};
use crate::google::RETURN_PATH;
use crate::popup::{Choice, Popup};
use crate::shared_link::{SharedLink, link_field};
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme::{self, Palette};
use crate::widgets::{
    DIALOG_WIDTH, dialog, enabled, labelled, select, small_button, text_link, toggle,
};

const CONSOLE: &str = "https://console.cloud.google.com";
const CONFLICT: u16 = 409;
const OWNERS_INVITE: &str = "owners-invite";

pub fn load(s: &State) {
    s.fetch(
        async |daemon| daemon.api().users().await,
        |remote, people| remote.people = people,
    );
    s.fetch(
        async |daemon| daemon.api().invites().await,
        |remote, invites| remote.open_invites = invites,
    );
    s.fetch(
        async |daemon| daemon.api().settings().await,
        |remote, settings| remote.settings = Some(settings),
    );
    s.fetch(
        async |daemon| daemon.api().google_client().await,
        |remote, client| remote.google_client = Some(client),
    );
    load_projects(s);
}

fn load_projects(s: &State) {
    s.fetch(
        async |daemon| daemon.api().shared_projects().await,
        |remote, projects| remote.shared_projects = Some(projects),
    );
}

pub fn load_project(s: &State, id: ProjectId) {
    load_projects(s);
    project::load_people(s, id, true);
}

pub fn columns(s: &State, p: &Palette, open: &OpenPage) -> [El; 2] {
    let left = col().child(people(s, p, open));
    let right = col()
        .child(open_invites(s, p, open))
        .children(owners_invite(s, p, open))
        .children(shared_projects(s, p, open))
        .children(google(s, p, open));
    [left, right]
}

pub fn project_columns(s: &State, p: &Palette, open: &OpenPage, id: ProjectId) -> [El; 2] {
    let name = open.page.title(s);
    let left = col().child(project::members(s, p, open, id, name, true));
    let right = col().child(project::manage(s, p, open, id, name));
    [left, right]
}

const fn role_name(texts: &Texts, role: Role) -> &'static str {
    match role {
        Role::Member => texts.admin.roles.member,
        Role::Admin => texts.admin.roles.admin,
    }
}

fn people(s: &State, p: &Palette, open: &OpenPage) -> El {
    let people = open.remote.people.iter();
    let people = people.map(|user| person_row(s, p, user));
    let list = col().w_full().gap(20.0).children(people);
    section(p, s.phrases.texts.admin.people, None, list)
}

fn person_row(s: &State, p: &Palette, user: &User) -> El {
    let texts = &s.phrases.texts.admin;
    let id = user.id;
    let reset_key = format!("reset-{id}");
    let reset = small_button(p, &reset_key, texts.reset);
    let name = user.name.to_string();
    let reset = enabled(reset, !s.is_running(&reset_key)).on_press(move |s: &mut State| {
        let name = name.clone();
        s.run_once_then(
            &reset_key,
            &[],
            async move |daemon| daemon.api().create_password_reset(id).await,
            move |s, reset, _| {
                let texts = &s.phrases.texts.admin;
                let text = fill(texts.reset_for, &[("name", &name)]);
                let path = format!("/reset-password#{}", reset.token);
                s.dialog = Some(SharedLink::open(s, texts.reset, text, Some(path)));
            },
        );
    });
    let title = fill(texts.remove_title, &[("name", &user.name)]);
    let remove = small_button(p, &format!("remove-{id}"), texts.remove);
    let remove = remove.on_press(move |s: &mut State| {
        let texts = &s.phrases.texts.admin;
        let run = move |s: &mut State| {
            let last_admin = s.phrases.texts.admin.last_admin;
            s.perform(
                Area::Dialog,
                &[(CONFLICT, last_admin)],
                async move |daemon| daemon.api().remove_user(id).await,
                |_, (), _| {},
            );
        };
        s.dialog = Some(Confirm::open(
            title.clone(),
            texts.remove_text,
            texts.remove,
            run,
        ));
    });
    let actions = vec![role_select(s, p, user), reset, remove];
    person(p, &user.name, &user.email, actions).key(format!("user-{id}"))
}

fn role_select(s: &State, p: &Palette, user: &User) -> El {
    let texts = s.phrases.texts;
    let (id, chosen) = (user.id, user.role);
    let key = format!("role-{id}");
    let label = fill(texts.admin.role_of, &[("name", &user.name)]);
    let is_free = !s.is_running(&key);
    let select = select(p, &key, &label, role_name(texts, chosen));
    enabled(select, is_free).on_press(move |s: &mut State| {
        let choices = [Role::Member, Role::Admin].map(|role| {
            let key = key.clone();
            let label = role_name(s.phrases.texts, role);
            Choice::new(label, role == chosen, move |s| {
                let last_admin = s.phrases.texts.admin.last_admin;
                s.run_once(&key, &[(CONFLICT, last_admin)], async move |daemon| {
                    daemon.api().change_role(id, &ChangeRole { role }).await
                });
            })
        });
        s.popup = Some(Popup::choices(key.as_str(), choices.into()));
    })
}

fn open_invites(s: &State, p: &Palette, open: &OpenPage) -> El {
    let texts = &s.phrases.texts.admin;
    let invite = small_button(p, "invite", texts.invite).on_press(crate::invite_person::open);
    let invites = open.remote.open_invites.iter();
    let invites = invites.map(|invite| invite_row(s, p, invite));
    let list = col().w_full().gap(16.0).children(invites);
    section(p, texts.open_invites, Some(invite), list)
}

fn invite_row(s: &State, p: &Palette, invite: &Invite) -> El {
    let texts = s.phrases.texts;
    let id = invite.id;
    let key = format!("revoke-{id}");
    let name = invite.email.as_ref();
    let name = name.map_or(texts.admin.link_invite, |email| email);
    let expires = Timestamp::from_second(invite.expires_at).unwrap_or_default();
    let day = s.phrases.dates.long_day(s.zone.local(expires).date());
    let detail = fill(texts.admin.until, &[("day", &day)]);
    let revoke = small_button(p, &key, texts.projects.revoke);
    let revoke = enabled(revoke, !s.is_running(&key)).on_press(move |s: &mut State| {
        s.run_once(&key, &[], async move |daemon| {
            daemon.api().revoke_invite(id).await
        });
    });
    person(p, name, &detail, vec![revoke]).key(format!("invite-{id}"))
}

fn owners_invite(s: &State, p: &Palette, open: &OpenPage) -> Option<El> {
    let settings = open.remote.settings.as_ref()?;
    let is_changing = s.is_running(OWNERS_INVITE);
    let is_on = settings.owners_invite_new_people != is_changing;
    let label = s.phrases.texts.admin.owners_invite;
    let toggle = toggle(p, OWNERS_INVITE, label, is_on);
    let toggle = enabled(toggle, !is_changing).on_press(move |s: &mut State| {
        let settings = Settings {
            owners_invite_new_people: !is_on,
        };
        s.run_once(OWNERS_INVITE, &[], async move |daemon| {
            daemon.api().change_settings(&settings).await
        });
    });
    Some(toggle)
}

fn shared_projects(s: &State, p: &Palette, open: &OpenPage) -> Option<El> {
    let texts = &s.phrases.texts.admin;
    let projects = open.remote.shared_projects.as_ref()?;
    let none = projects.is_empty();
    let links = projects
        .iter()
        .map(|project| page_link(p, Page::SharedProject(project.id), &project.name));
    let list = col()
        .w_full()
        .gap(8.0)
        .children(none.then(|| soft(p, texts.no_projects)))
        .children(links);
    Some(section(p, texts.projects, None, list))
}

fn google(s: &State, p: &Palette, open: &OpenPage) -> Option<El> {
    let texts = &s.phrases.texts.admin.google;
    let client = open.remote.google_client.as_ref()?.client_id.as_deref();
    let label = client.map_or(texts.guide, |_| texts.change);
    let state = client.map(|client| fill(texts.configured, &[("client", client)]));
    let state = state.as_deref().unwrap_or(texts.text);
    let set_up = small_button(p, "google-client", label).on_press(|s: &mut State, tx: &mut Tx| {
        s.dialog = Some(Dialog::GoogleClient(Form::new(["", ""])));
        tx.focus_when_shown(form::key(Area::Dialog, 0), false);
    });
    let content = col()
        .w_full()
        .gap(16.0)
        .items_start()
        .child(soft(p, state))
        .child(set_up);
    Some(section(p, texts.title, None, content))
}

pub fn google_client(scene: &Scene, form: &Form, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = &s.phrases.texts.admin.google;
    let steps = [
        ("/projectcreate", texts.steps.project),
        (
            "/apis/library/calendar-json.googleapis.com",
            texts.steps.api,
        ),
        ("/auth/overview", texts.steps.consent),
        ("/auth/audience", texts.steps.testers),
        ("/auth/clients/create", texts.steps.client),
    ];
    let steps = steps.into_iter().zip(1..).map(|((path, label), number)| {
        let link = text_link(p, path, label).grow(1.0).w(0.0).on_press(
            move |s: &mut State, tx: &mut Tx| {
                s.open_link(&format!("{CONSOLE}{path}"), tx);
            },
        );
        let number = text(format!("{number}."))
            .font(theme::SMALL_STRONG)
            .color(p.soft);
        row()
            .w_full()
            .gap(8.0)
            .items_center()
            .child(number)
            .child(link)
    });
    let session = s.data.session.as_ref();
    let redirect = session.map(|session| {
        let address = session.server.page(RETURN_PATH);
        labelled(p, texts.redirect, link_field(s, p, address))
    });
    let form = form::view(
        p,
        form,
        Area::Dialog,
        &[
            Input::new(texts.client_id, Kind::Text),
            Input::new(texts.client_secret, Kind::Secret).concealed(s.phrases.texts.common.reveal),
        ],
        None,
        s.phrases.texts.common.save,
        save_client,
    );
    let content = col()
        .w_full()
        .gap(16.0)
        .child(
            col()
                .role("list")
                .label(texts.guide)
                .w_full()
                .gap(4.0)
                .children(steps),
        )
        .children(redirect)
        .child(soft(p, texts.warning))
        .child(soft(p, texts.publish))
        .child(form);
    let size = (DIALOG_WIDTH, height);
    dialog(p, texts.title, size, |s| s.dialog = None, content)
}

fn save_client(s: &mut State, _: &mut Tx) {
    let Some(Dialog::GoogleClient(form)) = &s.dialog else {
        return;
    };
    let Some([client_id, client_secret]) = form.values() else {
        return;
    };
    let client = GoogleClient {
        client_id: client_id.trim().to_owned(),
        client_secret: client_secret.trim().to_owned(),
    };
    s.perform(
        Area::Dialog,
        &[],
        async move |daemon| daemon.api().set_google_client(&client).await,
        |_, (), _| {},
    );
}
