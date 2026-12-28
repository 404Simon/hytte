use hytte_client::types::{Name, ProjectDetails};
use rune::{El, Tx, row, text};

use crate::action::Area;
use crate::form::{self, Form, Input, Kind};
use crate::icons::Icon;
use crate::pages::Page;
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme::{self, CONTROL, ICON, Palette};
use crate::widgets::{DIALOG_WIDTH, dialog, pressable};

pub fn button(s: &State, p: &Palette) -> El {
    let label = s.phrases.texts.projects.create;
    pressable(row().key("new-project"), "button", label)
        .w_full()
        .h(CONTROL)
        .px(10.0)
        .gap(10.0)
        .items_center()
        .radius(12.0)
        .hover_fill(p.hover)
        .child(Icon::Plus.draw(ICON).color(p.soft))
        .child(text(label).font(theme::BODY_STRONG).color(p.soft))
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.dialog = Some(Dialog::NewProject(Form::new([""])));
            tx.focus_when_shown(form::key(Area::Dialog, 0), false);
        })
}

pub fn view(scene: &Scene, form: &Form, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = s.phrases.texts;
    let content = form::view(
        p,
        form,
        Area::Dialog,
        &[Input::new(texts.projects.name, Kind::Text)],
        None,
        texts.common.save,
        create,
    );
    let size = (DIALOG_WIDTH, height);
    dialog(p, texts.projects.create, size, |s| s.dialog = None, content)
}

fn create(s: &mut State, _: &mut Tx) {
    let Some(Dialog::NewProject(form)) = &s.dialog else {
        return;
    };
    let Some([name]) = form.values() else {
        return;
    };
    let details = ProjectDetails { name: Name(name) };
    s.perform(
        Area::Dialog,
        &[],
        async move |daemon| daemon.api().create_project(&details).await,
        |s, project, _| s.go_to(Page::Project(project.id)),
    );
}
