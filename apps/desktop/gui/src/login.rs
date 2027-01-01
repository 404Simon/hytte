use std::collections::HashMap;

use hytte_client::types::{Email, LoginRequest};
use hytte_client::{Headers, ServerAddress};
use hytte_texts::LoginTexts;
use rune::{Color, El, ScrollSpec, TextEdit, Tx, col, el, row, text};

use crate::action::{Action, Area};
use crate::icons::Icon;
use crate::landscape::landscape;
use crate::logo::logo;
use crate::state::State;
use crate::theme::{self, Palette, poster};
use crate::widgets::{
    Look, button, enabled, error_text, field, labelled, round_button, secret, text_link,
};

const FORM_WIDTH: f32 = 336.0;
const SCENE_SHARE: f32 = 0.36;
const UNAUTHORIZED: u16 = 401;

#[derive(Default)]
struct Header {
    name: TextEdit,
    value: TextEdit,
}

#[derive(Default)]
pub struct Login {
    server: TextEdit,
    headers: Vec<Header>,
    found: Option<(ServerAddress, Headers)>,
    email: TextEdit,
    password: TextEdit,
    pub action: Action,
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
        .child(
            col()
                .w(FORM_WIDTH)
                .pt(16.0)
                .pb(48.0)
                .child(
                    text(s.phrases.texts.login.title)
                        .role("heading")
                        .font(poster(72.0))
                        .color(p.ink)
                        .pb(28.0),
                )
                .child(match &s.login.found {
                    None => server_step(s, p),
                    Some((server, _)) => account_step(s, p, server),
                }),
        )
}

fn server_step(s: &State, p: &Palette) -> El {
    let texts = &s.phrases.texts.login;
    let login = &s.login;
    let server = field(p, &login.server, "server", texts.server)
        .placeholder("hytte.example.org", p.faint)
        .on_edit(|s: &mut State| &mut s.login.server)
        .on_submit(find_server);
    let headers = login.headers.iter().enumerate();
    let headers = headers.map(|(index, header)| header_row(s, p, index, header));
    col()
        .key("server-step")
        .gap(16.0)
        .child(labelled(p, texts.server, server))
        .children(headers)
        .children(problem(s, p))
        .child(
            enabled(
                button(p, "next", texts.next, Look::Primary),
                !login.action.is_running(),
            )
            .on_press(find_server),
        )
        .child(
            text_link(p, "add-header", texts.add_header)
                .on_press(|s: &mut State| s.login.headers.push(Header::default())),
        )
}

fn account_step(s: &State, p: &Palette, server: &ServerAddress) -> El {
    let texts = s.phrases.texts;
    let login = &s.login;
    let email = field(p, &login.email, "email", texts.account.email)
        .on_edit(|s: &mut State| &mut s.login.email)
        .on_submit(log_in);
    let password = field(p, &login.password, "password", texts.account.password)
        .on_edit(|s: &mut State| &mut s.login.password)
        .on_submit(log_in);
    let reveal = texts.common.reveal;
    let password = secret(p, &login.password, password, "password", reveal, |s| {
        Some(&mut s.login.password)
    });
    col()
        .key("account-step")
        .gap(16.0)
        .child(
            text(server.to_string())
                .font(theme::BODY)
                .color(p.soft)
                .wrap(),
        )
        .child(labelled(p, texts.account.email, email))
        .child(labelled(p, texts.account.password, password))
        .children(problem(s, p))
        .child(
            enabled(
                button(p, "log-in", texts.login.submit, Look::Primary),
                !login.action.is_running(),
            )
            .on_press(log_in),
        )
        .child(text_link(p, "forgot-password", texts.login.forgot).on_press(forgot_password))
        .child(
            enabled(
                text_link(p, "change-server", texts.login.change_server),
                !login.action.is_running(),
            )
            .on_press(|s: &mut State| {
                s.login.found = None;
                s.login.action = Action::default();
            }),
        )
}

fn problem(s: &State, p: &Palette) -> Option<El> {
    let error = s.login.action.error.as_deref()?;
    Some(error_text(p, error).key("problem"))
}

fn header_row(s: &State, p: &Palette, index: usize, header: &Header) -> El {
    let texts = &s.phrases.texts.login;
    let name = field(
        p,
        &header.name,
        &format!("header-name-{index}"),
        texts.header_name,
    )
    .placeholder(texts.header_name, p.faint)
    .on_edit_opt(move |s: &mut State| Some(&mut s.login.headers.get_mut(index)?.name))
    .on_submit(find_server);
    let value = field(
        p,
        &header.value,
        &format!("header-value-{index}"),
        texts.header_value,
    )
    .placeholder(texts.header_value, p.faint)
    .on_edit_opt(move |s: &mut State| Some(&mut s.login.headers.get_mut(index)?.value))
    .on_submit(find_server);
    let remove = round_button(
        p,
        &format!("remove-header-{index}"),
        Icon::Close,
        texts.remove_header,
        Color::TRANSPARENT,
    )
    .on_press(move |s: &mut State| {
        s.login.headers.remove(index);
    });
    row()
        .key(format!("header-{index}"))
        .w_full()
        .gap(8.0)
        .items_center()
        .child(el().w(0.0).grow(1.0).child(name))
        .child(el().w(0.0).grow(1.0).child(value))
        .child(remove)
}

fn typed_server(login: &Login, texts: &LoginTexts) -> Result<(ServerAddress, Headers), String> {
    let server = login.server.text.parse();
    let headers: HashMap<_, _> = login
        .headers
        .iter()
        .map(|header| (header.name.text.clone(), header.value.text.clone()))
        .collect();
    Ok((
        server.ok().ok_or_else(|| texts.invalid_server.to_owned())?,
        headers
            .try_into()
            .ok()
            .ok_or_else(|| texts.invalid_header.to_owned())?,
    ))
}

fn find_server(s: &mut State, _: &mut Tx) {
    let (server, headers) = match typed_server(&s.login, &s.phrases.texts.login) {
        Ok(typed) => typed,
        Err(problem) => {
            s.login.action.error = Some(problem);
            return;
        }
    };
    s.perform(
        Area::Login,
        &[],
        async move |daemon| {
            daemon.find_server(server.clone(), headers.clone()).await?;
            Ok((server, headers))
        },
        |s, found, tx| {
            s.login.found = Some(found);
            tx.focus("email", true);
        },
    );
}

fn forgot_password(s: &mut State, tx: &mut Tx) {
    if let Some((server, _)) = &s.login.found {
        s.open_link(&server.page("/forgot-password"), tx);
    }
}

fn log_in(s: &mut State, _: &mut Tx) {
    let Some((server, headers)) = s.login.found.clone() else {
        return;
    };
    let request = LoginRequest {
        email: Email(s.login.email.text.trim().to_owned()),
        password: s.login.password.text.clone(),
    };
    s.perform(
        Area::Login,
        &[(UNAUTHORIZED, s.phrases.texts.login.wrong)],
        async move |daemon| daemon.log_in(server, headers, request).await,
        |s, (), _| s.login = Login::default(),
    );
}
