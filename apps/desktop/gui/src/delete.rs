use hytte_client::{Occurrence, Scope};
use rune::{El, col, row};

use crate::action::Action;
use crate::editor::scope_buttons;
use crate::shell::Scene;
use crate::state::{Dialog, State, Undo};
use crate::widgets::{DIALOG_WIDTH, Look, button, dialog, enabled, error_text};

pub struct Deletion {
    occurrence: Occurrence,
    action: Action,
}

pub fn ask(s: &mut State) {
    if let Some(occurrence) = s.opened.clone() {
        s.dialog = Some(Dialog::Delete(Deletion {
            occurrence,
            action: Action::default(),
        }));
    }
}

pub fn view(scene: &Scene, deletion: &Deletion, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = s.phrases.texts;
    let Deletion { occurrence, action } = deletion;
    let buttons = if occurrence.source.event.repeats() {
        scope_buttons(s, p, &occurrence.scopes(), !action.busy, delete)
    } else {
        row()
            .w_full()
            .gap(12.0)
            .child(
                button(p, "cancel", texts.common.cancel, Look::Quiet)
                    .grow(1.0)
                    .on_press(|s: &mut State| s.dialog = None),
            )
            .child(
                enabled(
                    button(p, "confirm", texts.event.delete, Look::Primary).grow(1.0),
                    !action.busy,
                )
                .on_press(|s: &mut State| delete(s, Scope::All)),
            )
    };
    let error = action.error.as_deref();
    let content = col()
        .w_full()
        .gap(16.0)
        .children(error.map(|error| error_text(p, error)))
        .child(buttons.key("buttons"));
    let size = (DIALOG_WIDTH, height);
    dialog(
        p,
        texts.event.confirm_delete,
        size,
        |s| s.dialog = None,
        content,
    )
}

fn delete(s: &mut State, scope: Scope) {
    let Some(Dialog::Delete(Deletion { occurrence, action })) = &mut s.dialog else {
        return;
    };
    if !action.start() {
        return;
    }
    let id = occurrence.id();
    s.link().run(
        async move |daemon| daemon.api().delete(id, scope).await,
        |s, deleted, tx| match deleted {
            Ok(deleted) => {
                s.dialog = None;
                s.close_event();
                let text = s.phrases.texts.event.deleted.to_owned();
                s.toast_with_undo(text, Undo::Delete(deleted), tx);
            }
            Err(error) => {
                let message = s.phrases.error(&error, &[]);
                if let Some(Dialog::Delete(Deletion { action, .. })) = &mut s.dialog {
                    action.fail(message);
                }
            }
        },
    );
}
