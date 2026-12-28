use std::sync::Arc;

use hytte_client::types::{
    ChangeProjectRole, Member, Name, ProjectDetails, ProjectId, ProjectInvite, Trash,
};
use hytte_client::{Deleted, OccurrenceId, Project};
use hytte_texts::fill;
use rune::{El, Tx, col, text};

use super::{OpenPage, Page, person, section, soft};
use crate::action::Area;
use crate::calendar_dialog::{CalendarDialog, toggle_in};
use crate::confirm::Confirm;
use crate::form::{self, Input, Kind};
use crate::icons::Icon;
use crate::invite::{Invite, choose_role, role_name};
use crate::state::State;
use crate::theme::{Palette, Tones, poster};
use crate::widgets::{
    Look, button, enabled, pressable, round_button, select, sidebar_toggle, small_button,
};

const CONFLICT: u16 = 409;

pub fn load(s: &State, id: ProjectId) {
    let Some(project) = s.data.copy.project(id) else {
        return;
    };
    if !project.is_personal() {
        load_people(s, id, project.is_owner());
    }
    if project.is_managed() {
        s.fetch(
            async move |daemon| daemon.api().trash(id).await,
            |remote, trash| remote.trash = Some(trash),
        );
    }
}

pub fn load_people(s: &State, id: ProjectId, manages: bool) {
    s.fetch(
        async move |daemon| daemon.api().members(id).await,
        |remote, members| remote.members = members,
    );
    if manages {
        s.fetch(
            async move |daemon| daemon.api().project_invites(id).await,
            |remote, invites| remote.invites = invites,
        );
    }
}

pub fn columns(s: &State, p: &Palette, open: &OpenPage, id: ProjectId) -> [El; 2] {
    let projects = s.data.copy.sorted_projects();
    let Some(project) = projects.iter().find(|project| project.id() == id) else {
        return [col(), col()];
    };
    let name = s.phrases.project_name(project);
    let is_shared = !project.is_personal();
    let manages = is_shared && project.is_owner();
    let trash = open.remote.trash.as_ref();
    let left = col()
        .child(calendars(s, p, project))
        .child(visibility(s, p, id))
        .children(manages.then(|| manage(s, p, open, id, name)));
    let right = col()
        .children(is_shared.then(|| members(s, p, open, id, name, manages)))
        .children(trash.map(|trash| trashed(s, p, trash, id)));
    [left, right]
}

fn calendars(s: &State, p: &Palette, project: &Arc<Project>) -> El {
    let texts = s.phrases.texts;
    let create = project.is_managed().then(|| {
        let project = Arc::clone(project);
        round_button(
            p,
            "new-calendar",
            Icon::Plus,
            texts.calendars.create,
            p.hover,
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.dialog = Some(CalendarDialog::open(Arc::clone(&project), None));
            tx.focus_when_shown(form::key(Area::Dialog, 0), false);
        })
    });
    let none = project.calendars.is_empty();
    let rows = project.calendars.iter().map(|calendar| {
        let tones = Tones::new(p, calendar);
        let name = calendar.name.as_str();
        let (project, chosen) = (Arc::clone(project), Arc::clone(calendar));
        pressable(
            col().key(format!("edit-calendar-{}", calendar.id)),
            "button",
            name,
        )
        .w_full()
        .px(16.0)
        .py(14.0)
        .radius(17.0)
        .fill(tones.slab)
        .press_scale(0.98)
        .child(text(name).font(poster(30.0)).color(tones.ink).wrap())
        .on_press(move |s: &mut State| {
            let calendar = Some(Arc::clone(&chosen));
            s.dialog = Some(CalendarDialog::open(Arc::clone(&project), calendar));
        })
    });
    let list = col()
        .w_full()
        .gap(8.0)
        .children(none.then(|| soft(p, texts.projects.no_calendars)))
        .children(rows);
    section(p, texts.calendars.title, create, list)
}

fn visibility(s: &State, p: &Palette, id: ProjectId) -> El {
    let texts = s.phrases.texts;
    let is_shown = !s.data.copy.sidebar.hidden_projects.contains(&id);
    let toggle = sidebar_toggle(p, texts.sidebar.shown, is_shown).on_press(move |s: &mut State| {
        s.arrange_sidebar(|sidebar| toggle_in(&mut sidebar.hidden_projects, id));
    });
    section(p, texts.projects.only_for_you, None, toggle)
}

pub fn manage(s: &State, p: &Palette, open: &OpenPage, id: ProjectId, name: &str) -> El {
    let texts = s.phrases.texts;
    let rename = form::view(
        p,
        &open.form,
        Area::Page,
        &[Input::new(texts.projects.rename, Kind::Text)],
        None,
        texts.common.save,
        move |s, _| rename(s, id),
    );
    let done = open
        .form
        .action
        .done
        .then(|| soft(p, texts.projects.saved).role("status"));
    let name = name.to_owned();
    let delete = button(p, "delete-project", texts.projects.delete, Look::Danger)
        .w_full()
        .on_press(move |s: &mut State| {
            let texts = &s.phrases.texts.projects;
            let title = fill(texts.delete_title, &[("project", &name)]);
            let run = move |s: &mut State| {
                s.perform(
                    Area::Dialog,
                    &[],
                    async move |daemon| daemon.api().delete_project(id).await,
                    move |s, (), _| s.leave(Page::SharedProject(id)),
                );
            };
            s.dialog = Some(Confirm::open(title, texts.delete_text, texts.delete, run));
        });
    let content = col()
        .w_full()
        .gap(12.0)
        .child(rename)
        .children(done)
        .child(delete);
    section(p, texts.projects.manage, None, content)
}

fn rename(s: &mut State, id: ProjectId) {
    let Some([name]) = s.pages.last().and_then(|open| open.form.values()) else {
        return;
    };
    let details = ProjectDetails { name: Name(name) };
    s.perform(
        Area::Page,
        &[],
        async move |daemon| daemon.api().rename_project(id, &details).await,
        |_, (), _| {},
    );
}

pub fn members(
    s: &State,
    p: &Palette,
    open: &OpenPage,
    id: ProjectId,
    project: &str,
    manages: bool,
) -> El {
    let texts = &s.phrases.texts.projects;
    let invite = manages.then(|| {
        small_button(p, "invite", texts.invite).on_press(move |s: &mut State, tx: &mut Tx| {
            s.dialog = Some(Invite::open(id));
            tx.focus_when_shown(form::key(Area::Dialog, 0), false);
        })
    });
    let members = open.remote.members.iter();
    let members = members.map(|member| member_row(s, p, member, id, project, manages));
    let invites = open.remote.invites.iter();
    let invites = invites.map(|invite| invite_row(s, p, invite, id));
    let list = col().w_full().gap(16.0).children(members).children(invites);
    section(p, texts.members, invite, list)
}

fn member_row(
    s: &State,
    p: &Palette,
    member: &Member,
    id: ProjectId,
    project: &str,
    manages: bool,
) -> El {
    let texts = &s.phrases.texts.projects;
    let (user, role) = (member.id, member.role);
    let shown = role_name(s.phrases.texts, role);
    let key = format!("role-{user}");
    let role = if manages {
        let label = fill(texts.role_of, &[("name", &member.name)]);
        let is_free = !s.is_running(&key);
        let select = select(p, &key, &label, shown);
        enabled(select, is_free).on_press(move |s: &mut State| {
            let below = key.clone();
            choose_role(s, key.clone(), role, move |s, role| {
                let last_owner = s.phrases.texts.projects.last_owner;
                s.run_once(&below, &[(CONFLICT, last_owner)], async move |daemon| {
                    let role = ChangeProjectRole { role };
                    daemon.api().change_member(id, user, &role).await
                });
            });
        })
    } else {
        soft(p, shown)
    };
    let is_self = s.data.user().is_some_and(|own| own.id == user);
    let (title, label) = if is_self {
        let title = fill(texts.leave_title, &[("project", project)]);
        (title, texts.leave)
    } else {
        let title = fill(texts.remove_title, &[("name", &member.name)]);
        (title, texts.remove)
    };
    let remove = (manages || is_self).then(|| {
        small_button(p, &format!("remove-{user}"), label).on_press(move |s: &mut State| {
            let texts = &s.phrases.texts.projects;
            let run = move |s: &mut State| {
                let last_owner = s.phrases.texts.projects.last_owner;
                s.perform(
                    Area::Dialog,
                    &[(CONFLICT, last_owner)],
                    async move |daemon| daemon.api().remove_member(id, user).await,
                    |_, (), _| {},
                );
            };
            s.dialog = Some(Confirm::open(title.clone(), texts.remove_text, label, run));
        })
    });
    let actions = [Some(role), remove].into_iter().flatten().collect();
    person(p, &member.name, &member.email, actions).key(format!("member-{user}"))
}

fn invite_row(s: &State, p: &Palette, invite: &ProjectInvite, project: ProjectId) -> El {
    let texts = &s.phrases.texts.projects;
    let id = invite.id;
    let key = format!("revoke-{id}");
    let role = role_name(s.phrases.texts, invite.role);
    let detail = format!("{} · {role}", texts.invited);
    let revoke = small_button(p, &key, texts.revoke);
    let revoke = enabled(revoke, !s.is_running(&key)).on_press(move |s: &mut State| {
        s.run_once(&key, &[], async move |daemon| {
            daemon.api().revoke_project_invite(project, id).await
        });
    });
    person(p, &invite.email, &detail, vec![revoke]).key(format!("invite-{id}"))
}

fn trashed(s: &State, p: &Palette, trash: &Trash, project: ProjectId) -> El {
    let texts = s.phrases.texts;
    let day = |day| s.phrases.dates.long_date(day);
    let calendars = trash.calendars.iter().map(|calendar| {
        let deleted = Deleted::Calendar(project, calendar.id);
        let detail = texts.calendars.title.to_owned();
        trash_row(
            s,
            p,
            &calendar.name,
            &detail,
            deleted,
            calendar.id.to_string(),
        )
    });
    let events = trash.events.iter().map(|event| {
        let deleted = Deleted::Event(event.id);
        let detail = day(event.first_day);
        trash_row(s, p, &event.title, &detail, deleted, event.id.to_string())
    });
    let occurrences = trash.occurrences.iter().map(|occurrence| {
        let id = OccurrenceId {
            event: occurrence.event_id,
            date: occurrence.date,
        };
        let deleted = Deleted::Occurrence(id);
        let detail = day(occurrence.date);
        trash_row(s, p, &occurrence.title, &detail, deleted, id.to_string())
    });
    let rows: Vec<El> = calendars.chain(events).chain(occurrences).collect();
    let hint = if rows.is_empty() {
        texts.projects.trash_empty
    } else {
        texts.projects.trash_text
    };
    let content = col().w_full().gap(16.0).child(soft(p, hint)).children(rows);
    section(p, texts.projects.trash, None, content)
}

fn trash_row(s: &State, p: &Palette, name: &str, detail: &str, deleted: Deleted, id: String) -> El {
    let key = format!("restore-{id}");
    let restore = small_button(p, &key, s.phrases.texts.projects.restore);
    let restore = enabled(restore, !s.is_running(&key)).on_press(move |s: &mut State| {
        s.run_once(&key, &[], async move |daemon| {
            daemon.api().restore(deleted).await
        });
    });
    person(p, name, detail, vec![restore]).key(id)
}
