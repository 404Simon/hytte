use hytte_client::types::{CreateProjectInvite, Email, ProjectId, ProjectRole};
use hytte_texts::{Texts, fill};
use rune::{El, Tx};

use crate::action::Area;
use crate::form::{self, Form, Input, Kind};
use crate::popup::{Choice, Popup};
use crate::shared_link::SharedLink;
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::widgets::{DIALOG_WIDTH, dialog, labelled, select};

const FORBIDDEN: u16 = 403;
const CONFLICT: u16 = 409;
const BAD_GATEWAY: u16 = 502;

pub struct Invite {
    project: ProjectId,
    role: ProjectRole,
    pub form: Form,
}

impl Invite {
    pub fn open(project: ProjectId) -> Dialog {
        Dialog::Invite(Self {
            project,
            role: ProjectRole::Editor,
            form: Form::new([""]),
        })
    }
}

pub const fn role_name(texts: &Texts, role: ProjectRole) -> &'static str {
    let roles = &texts.projects.roles;
    match role {
        ProjectRole::Viewer => roles.viewer,
        ProjectRole::Editor => roles.editor,
        ProjectRole::Owner => roles.owner,
    }
}

pub fn choose_role(
    s: &mut State,
    below: String,
    chosen: ProjectRole,
    choose: impl Fn(&mut State, ProjectRole) + Clone + 'static,
) {
    let roles = [ProjectRole::Viewer, ProjectRole::Editor, ProjectRole::Owner];
    let choices = roles.map(|role| {
        let choose = choose.clone();
        let label = role_name(s.phrases.texts, role);
        Choice::new(label, role == chosen, move |s| choose(s, role))
    });
    s.popup = Some(Popup::choices(below, choices.into()));
}

pub fn view(scene: &Scene, invite: &Invite, height: f32) -> El {
    const ROLE: &str = "invite-role";
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = s.phrases.texts;
    let role = invite.role;
    let chosen = role_name(texts, role);
    let roles = select(p, ROLE, texts.projects.role, chosen).on_press(move |s: &mut State| {
        choose_role(s, ROLE.to_owned(), role, |s, role| {
            if let Some(Dialog::Invite(invite)) = &mut s.dialog {
                invite.role = role;
            }
        });
    });
    let content = form::view(
        p,
        &invite.form,
        Area::Dialog,
        &[Input::new(texts.account.email, Kind::Email)],
        Some(labelled(p, texts.projects.role, roles)),
        texts.projects.invite,
        send,
    );
    let size = (DIALOG_WIDTH, height);
    let title = texts.projects.invite_title;
    dialog(p, title, size, |s| s.dialog = None, content)
}

fn send(s: &mut State, _: &mut Tx) {
    let Some(Dialog::Invite(invite)) = &s.dialog else {
        return;
    };
    let Some([email]) = invite.form.values() else {
        return;
    };
    let project = invite.project;
    let invite = CreateProjectInvite {
        email: Email(email.trim().to_owned()),
        role: invite.role,
    };
    let texts = &s.phrases.texts.projects;
    s.perform(
        Area::Dialog,
        &[
            (FORBIDDEN, texts.new_people_blocked),
            (CONFLICT, texts.already_in),
            (BAD_GATEWAY, texts.mail_failed),
        ],
        async move |daemon| daemon.api().invite_to_project(project, &invite).await,
        |s, created, _| {
            let texts = &s.phrases.texts.projects;
            let text = if created.token.is_some() {
                texts.link_for
            } else {
                texts.invite_done
            };
            let text = fill(text, &[("email", &created.email)]);
            let path = created.token.map(|token| format!("/invite#{token}"));
            s.dialog = Some(SharedLink::open(s, texts.invite_title, text, path));
        },
    );
}
