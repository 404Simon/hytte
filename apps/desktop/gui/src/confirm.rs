use std::rc::Rc;

use rune::{El, col, row, text};

use crate::action::Action;
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme;
use crate::widgets::{DIALOG_WIDTH, Look, button, dialog, enabled, error_text};

pub struct Confirm {
    title: String,
    text: &'static str,
    label: &'static str,
    run: Rc<dyn Fn(&mut State)>,
    pub action: Action,
}

impl Confirm {
    pub fn open(
        title: String,
        text: &'static str,
        label: &'static str,
        run: impl Fn(&mut State) + 'static,
    ) -> Dialog {
        Dialog::Confirm(Self {
            title,
            text,
            label,
            run: Rc::new(run),
            action: Action::default(),
        })
    }
}

pub fn view(scene: &Scene, confirm: &Confirm, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let run = Rc::clone(&confirm.run);
    let cancel = button(p, "cancel", s.phrases.texts.common.cancel, Look::Quiet)
        .grow(1.0)
        .on_press(|s: &mut State| s.dialog = None);
    let confirmed = button(p, "confirm", confirm.label, Look::Primary).grow(1.0);
    let confirmed =
        enabled(confirmed, !confirm.action.is_running()).on_press(move |s: &mut State| run(s));
    let error = confirm.action.error.as_deref();
    let content = col()
        .w_full()
        .gap(20.0)
        .child(text(confirm.text).font(theme::BODY).color(p.soft).wrap())
        .children(error.map(|error| error_text(p, error)))
        .child(
            row()
                .key("buttons")
                .w_full()
                .gap(12.0)
                .child(cancel)
                .child(confirmed),
        );
    let size = (DIALOG_WIDTH, height);
    dialog(p, &confirm.title, size, |s| s.dialog = None, content)
}
