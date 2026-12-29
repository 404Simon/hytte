use rune::{El, TextEdit, Tx, col, text};

use crate::action::{Action, Area};
use crate::state::State;
use crate::theme::{self, Palette};
use crate::widgets::{Look, button, enabled, error_text, field, labelled, secret};

const SHORTEST_PASSWORD: usize = 10;

#[derive(Default)]
pub struct Form {
    edits: Vec<TextEdit>,
    pub action: Action,
}

pub struct Input<'a> {
    pub label: &'a str,
    pub hint: Option<&'a str>,
    pub reveal: Option<&'a str>,
    pub kind: Kind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Email,
    OptionalEmail,
    Secret,
    NewPassword,
}

impl Kind {
    fn accepts(self, value: &str) -> bool {
        match self {
            Self::Text => !value.trim().is_empty(),
            Self::Email => value.trim().contains('@'),
            Self::OptionalEmail => value.trim().is_empty() || Self::Email.accepts(value),
            Self::Secret => !value.is_empty(),
            Self::NewPassword => value.chars().count() >= SHORTEST_PASSWORD,
        }
    }
}

impl<'a> Input<'a> {
    pub const fn new(label: &'a str, kind: Kind) -> Self {
        Self {
            label,
            hint: None,
            reveal: None,
            kind,
        }
    }

    pub const fn hint(self, hint: &'a str) -> Self {
        Self {
            hint: Some(hint),
            ..self
        }
    }

    pub const fn concealed(self, reveal: &'a str) -> Self {
        Self {
            reveal: Some(reveal),
            ..self
        }
    }
}

impl Form {
    pub fn new<const N: usize>(values: [&str; N]) -> Self {
        Self {
            edits: values.map(TextEdit::new).into(),
            action: Action::default(),
        }
    }

    pub fn clear(&mut self) {
        self.edits.fill_with(TextEdit::default);
    }

    pub fn values<const N: usize>(&self) -> Option<[String; N]> {
        let values: Vec<_> = self.edits.iter().map(|edit| edit.text.clone()).collect();
        values.try_into().ok()
    }
}

pub fn key(area: Area, index: usize) -> String {
    format!("{}-{index}", area.key())
}

fn current(s: &mut State, area: Area) -> Option<&mut Form> {
    match area {
        Area::Login => None,
        Area::Dialog => s.dialog.as_mut()?.form(),
        Area::Page => s.pages.last_mut().map(|open| &mut open.form),
    }
}

fn edit_at(
    area: Area,
    index: usize,
) -> impl for<'a> Fn(&'a mut State) -> Option<&'a mut TextEdit> + Copy + 'static {
    move |s| current(s, area)?.edits.get_mut(index)
}

pub fn view(
    p: &Palette,
    form: &Form,
    area: Area,
    inputs: &[Input<'_>],
    choices: Option<El>,
    label: &str,
    submit: impl Fn(&mut State, &mut Tx) + Clone + 'static,
) -> El {
    let submit = checked(area, inputs, submit);
    let fields = inputs.iter().zip(&form.edits).enumerate();
    let fields = fields.map(|(index, (input, edit))| {
        let key = key(area, index);
        let lens = edit_at(area, index);
        let field = field(p, edit, &key, input.label)
            .on_edit_opt(lens)
            .on_submit(submit.clone());
        let field = match input.reveal {
            Some(reveal) => secret(p, edit, field, &key, reveal, lens),
            None => field,
        };
        let hint = input
            .hint
            .map(|hint| text(hint).font(theme::SMALL).color(p.soft).wrap());
        labelled(p, input.label, field).children(hint)
    });
    let error = form.action.error.as_deref();
    let send = enabled(
        button(p, &format!("{}-submit", area.key()), label, Look::Primary).w_full(),
        !form.action.is_running(),
    );
    col()
        .w_full()
        .gap(16.0)
        .children(fields)
        .children(choices)
        .children(error.map(|error| error_text(p, error).key(format!("{}-error", area.key()))))
        .child(send.on_press(submit))
}

fn checked(
    area: Area,
    inputs: &[Input<'_>],
    submit: impl Fn(&mut State, &mut Tx) + Clone + 'static,
) -> impl Fn(&mut State, &mut Tx) + Clone + 'static {
    let kinds: Vec<_> = inputs.iter().map(|input| input.kind).collect();
    move |s, tx| {
        let Some(form) = current(s, area) else {
            return;
        };
        let mut values = kinds.iter().zip(&form.edits);
        match values.position(|(kind, edit)| !kind.accepts(&edit.text)) {
            Some(index) => tx.focus(key(area, index), true),
            None => submit(s, tx),
        }
    }
}
