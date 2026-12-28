use rune::{El, Tx, col, row, text};

use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme::{self, FIELD_RADIUS, LARGE_CONTROL, Palette};
use crate::widgets::{DIALOG_WIDTH, Look, button, dialog};

pub struct SharedLink {
    title: &'static str,
    text: String,
    link: Option<String>,
}

impl SharedLink {
    pub fn open(s: &State, title: &'static str, text: String, path: Option<String>) -> Dialog {
        let session = s.data.session.as_ref();
        Dialog::SharedLink(Self {
            title,
            text,
            link: session.and_then(|session| Some(session.server.page(&path?))),
        })
    }
}

pub fn view(scene: &Scene, shared: &SharedLink, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let link = shared.link.clone().map(|link| link_field(s, p, link));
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

pub fn link_field(s: &State, p: &Palette, link: String) -> El {
    let label = s.phrases.texts.common.copy_link;
    let shown = text(link.as_str())
        .font(theme::BODY)
        .color(p.ink)
        .truncate();
    let copy =
        button(p, "copy-link", label, Look::Primary).on_press(move |s: &mut State, tx: &mut Tx| {
            tx.copy(link.as_str());
            s.toast(s.phrases.texts.common.copied.to_owned(), tx);
        });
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
        .child(copy)
}
