use hytte_client::ServerAddress;
use hytte_client::types::{Email, LoginRequest};
use rune::{El, ScrollSpec, TextEdit, Tx, col, el, text};

use crate::action::Action;
use crate::landscape::landscape;
use crate::logo::logo;
use crate::state::State;
use crate::theme::{Palette, poster};
use crate::widgets::{Look, button, enabled, error_text, field, labelled};

const FORM_WIDTH: f32 = 336.0;
const SCENE_SHARE: f32 = 0.36;
const UNAUTHORIZED: u16 = 401;

#[derive(Default)]
pub struct Login {
    server: TextEdit,
    email: TextEdit,
    password: TextEdit,
    action: Action,
}

pub fn view(s: &State, p: &Palette, width: f32, height: f32) -> El {
    let scene_height = height * SCENE_SHARE;
    let scene = el()
        .size(width, scene_height)
        .child(landscape(p, s.today(), width, scene_height))
        .child(logo(p).absolute(20.0, 20.0));
    col()
        .key("login")
        .size(width, height)
        .fill(p.panel)
        .scroll(ScrollSpec::default())
        .items_center()
        .child(scene)
        .child(form(s, p))
}

fn form(s: &State, p: &Palette) -> El {
    let texts = s.phrases.texts;
    let login = &s.login;
    let input = |edit, key, label, lens: fn(&mut State) -> &mut TextEdit| {
        field(p, edit, key, label).on_edit(lens).on_submit(submit)
    };
    let server = input(&login.server, "server", texts.login.server, |s| {
        &mut s.login.server
    })
    .placeholder("hytte.example.org", p.faint);
    let email = input(&login.email, "email", texts.account.email, |s| {
        &mut s.login.email
    });
    let password = input(&login.password, "password", texts.account.password, |s| {
        &mut s.login.password
    })
    .secure();
    col()
        .w(FORM_WIDTH)
        .gap(16.0)
        .pt(16.0)
        .pb(48.0)
        .child(
            text(texts.login.title)
                .role("heading")
                .font(poster(72.0))
                .color(p.ink)
                .pb(12.0),
        )
        .child(labelled(p, texts.login.server, server))
        .child(labelled(p, texts.account.email, email))
        .child(labelled(p, texts.account.password, password))
        .children(
            login
                .action
                .error
                .as_deref()
                .map(|error| error_text(p, error)),
        )
        .child(
            enabled(
                button(p, "log-in", texts.login.submit, Look::Primary),
                !login.action.busy,
            )
            .on_press(submit),
        )
}

fn submit(s: &mut State, _: &mut Tx) {
    let texts = s.phrases.texts;
    let Ok(server) = s.login.server.text.parse::<ServerAddress>() else {
        s.login.action.error = Some(texts.login.invalid_server.to_owned());
        return;
    };
    let request = LoginRequest {
        email: Email(s.login.email.text.trim().to_owned()),
        password: s.login.password.text.clone(),
    };
    if !s.login.action.start() {
        return;
    }
    s.link().run(
        async move |daemon| daemon.log_in(server, request).await,
        |s, result, _| match result {
            Ok(()) => s.login = Login::default(),
            Err(error) => {
                let messages = [(UNAUTHORIZED, s.phrases.texts.login.wrong)];
                s.login.action.fail(s.phrases.error(&error, &messages));
            }
        },
    );
}
