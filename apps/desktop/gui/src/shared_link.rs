use rune::{El, Tx, col, row, text};

use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme::{self, FIELD_RADIUS, LARGE_CONTROL};
use crate::widgets::{DIALOG_WIDTH, Look, button, dialog};

pub struct SharedLink {
    title: &'static str,
    text: String,
    link: Option<String>,
    is_copied: bool,
}

impl SharedLink {
    pub fn open(s: &State, title: &'static str, text: String, path: Option<String>) -> Dialog {
        let session = s.data.session.as_ref();
        Dialog::SharedLink(Self {
            title,
            text,
            link: session.and_then(|session| Some(session.server.page(&path?))),
            is_copied: false,
        })
    }
}

pub fn view(scene: &Scene, shared: &SharedLink, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = &s.phrases.texts.common;
    let label = if shared.is_copied {
        texts.copied
    } else {
        texts.copy_link
    };
    let link = shared.link.as_deref().map(|link| {
        let shown = text(link).font(theme::BODY).color(p.ink).truncate();
        row()
            .w_full()
            .gap(8.0)
            .child(
                col()
                    .grow(1.0)
                    .w(0.0)
                    .h(LARGE_CONTROL)
                    .px(16.0)
                    .justify_center()
                    .radius(FIELD_RADIUS)
                    .fill(p.hover)
                    .child(shown),
            )
            .child(button(p, "copy-link", label, Look::Primary).on_press(copy))
    });
    let content = col()
        .w_full()
        .gap(16.0)
        .child(
            text(shared.text.as_str())
                .font(theme::BODY)
                .color(p.ink)
                .wrap(),
        )
        .children(link);
    let size = (DIALOG_WIDTH, height);
    dialog(p, shared.title, size, |s| s.dialog = None, content)
}

fn copy(s: &mut State, tx: &mut Tx) {
    if let Some(Dialog::SharedLink(shared)) = &mut s.dialog
        && let Some(link) = &shared.link
    {
        tx.copy(link.as_str());
        shared.is_copied = true;
    }
}
