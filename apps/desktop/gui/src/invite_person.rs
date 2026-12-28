use hytte_client::types::{CreateInvite, Email};
use rune::{El, Tx};

use crate::action::Area;
use crate::form::{self, Form, Input, Kind};
use crate::shared_link::SharedLink;
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::widgets::{DIALOG_WIDTH, dialog};

const CONFLICT: u16 = 409;
const NOT_IMPLEMENTED: u16 = 501;
const BAD_GATEWAY: u16 = 502;

pub fn open(s: &mut State, tx: &mut Tx) {
    s.dialog = Some(Dialog::InvitePerson(Form::new([""])));
    tx.focus_when_shown(form::key(Area::Dialog, 0), false);
}

pub fn view(scene: &Scene, form: &Form, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = &s.phrases.texts.admin;
    let content = form::view(
        p,
        form,
        Area::Dialog,
        &[Input::new(texts.email, Kind::OptionalEmail).hint(texts.email_hint)],
        None,
        texts.create,
        create,
    );
    let size = (DIALOG_WIDTH, height);
    let title = texts.invite_title;
    dialog(p, title, size, |s| s.dialog = None, content)
}

fn create(s: &mut State, _: &mut Tx) {
    let Some(Dialog::InvitePerson(form)) = &s.dialog else {
        return;
    };
    let Some([email]) = form.values() else {
        return;
    };
    let email = email.trim();
    let invite = CreateInvite {
        email: (!email.is_empty()).then(|| Email(email.to_owned())),
    };
    let texts = &s.phrases.texts.admin;
    s.perform(
        Area::Dialog,
        &[
            (CONFLICT, texts.taken),
            (NOT_IMPLEMENTED, texts.mail_disabled),
            (BAD_GATEWAY, texts.mail_failed),
        ],
        async move |daemon| daemon.api().invite(&invite).await,
        |s, created, _| {
            let texts = &s.phrases.texts.admin;
            let path = Some(format!("/invite#{}", created.token));
            let text = texts.link_ready.to_owned();
            s.dialog = Some(SharedLink::open(s, texts.invite_title, text, path));
        },
    );
}
