use hytte_client::Theme;
use rune::{Cx, El, el, row, text};

use crate::state::{Dialog, State};
use crate::theme::{self, PANEL_RADIUS, Palette};
use crate::widgets::pressable;
use crate::{
    calendar, calendar_dialog, confirm, delete, editor, event_sheet, google, import, invite,
    invite_person, login, new_project, pages, popup, reminders, search, shared_link, sidebar,
    subscriptions,
};

const GAP: f32 = 8.0;
const DOCK_FROM: f32 = 1360.0;
const NOTICE: f32 = 48.0;

pub struct Scene<'a> {
    pub state: &'a State,
    pub palette: Palette,
    pub docked: bool,
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.data.preferences.theme {
        Theme::System => cx.system_dark(),
        Theme::Light => false,
        Theme::Dark => true,
    };
    let p = Palette::new(dark);
    cx.focus_ring(2.0, 2.0, p.accent);
    let (width, height) = cx.window_size();
    let root = el().size(width, height).fill(p.side);
    if s.data.session.is_none() {
        return root
            .child(login::view(s, &p, width, height))
            .children(toast(s, &p));
    }
    let scene = Scene {
        state: s,
        palette: p,
        docked: width >= DOCK_FROM,
    };
    import::accept_drops(root)
        .child(signed_in(&scene, width, height))
        .children(covering_sheet(&scene, height))
        .children(dialog(&scene, width, height).or_else(|| pages::invite_prompt(&scene, height)))
        .children(s.popup.as_ref().map(|popup| popup::view(s, &p, popup)))
        .children(toast(s, &p).or_else(|| offline(s, &p)))
}

fn signed_in(scene: &Scene, width: f32, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        docked,
    } = scene;
    let inner = height - GAP * 2.0;
    let dock = s
        .opened
        .as_ref()
        .filter(|_| *docked)
        .map(|opened| event_sheet::view(scene, opened, inner).ml(GAP));
    let dock_width = dock.as_ref().map_or(0.0, |_| event_sheet::DOCKED + GAP);
    let navigation = sidebar::width(width);
    let wide = sidebar::is_wide(width);
    let main = width - navigation - dock_width - GAP;
    row()
        .size(width, height)
        .py(GAP)
        .child(sidebar::view(scene, width))
        .child(
            el().key("main")
                .size(main, inner)
                .clip_rounded(PANEL_RADIUS)
                .fill(p.panel)
                .child(s.pages.last().map_or_else(
                    || calendar::view(scene, main, inner, wide),
                    |open| pages::view(scene, open, main, inner),
                )),
        )
        .children(dock)
}

fn covering_sheet(scene: &Scene, height: f32) -> Option<El> {
    let opened = scene.state.opened.as_ref().filter(|_| !scene.docked)?;
    Some(event_sheet::covering(scene, opened, height))
}

fn dialog(scene: &Scene, width: f32, height: f32) -> Option<El> {
    Some(match scene.state.dialog.as_ref()? {
        Dialog::Day(day) => calendar::day_dialog(scene, *day, height),
        Dialog::Editor(editor) => editor::view(scene, editor, (width, height)),
        Dialog::Delete(deletion) => delete::view(scene, deletion, height),
        Dialog::Calendar(open) => calendar_dialog::view(scene, open, height),
        Dialog::Confirm(confirm) => confirm::view(scene, confirm, height),
        Dialog::Google(id) => google::view(scene, *id, height),
        Dialog::GoogleClient(form) => pages::google_client(scene, form, height),
        Dialog::InvitePerson(form) => invite_person::view(scene, form, height),
        Dialog::Invite(invite) => invite::view(scene, invite, height),
        Dialog::NewProject(form) => new_project::view(scene, form, height),
        Dialog::NewSubscription(open) => subscriptions::new_view(scene, open, height),
        Dialog::Reminders(open) => reminders::view(scene, open, height),
        Dialog::Search(panel) => search::view(scene, panel, height),
        Dialog::SharedLink(shared) => shared_link::view(scene, shared, height),
        Dialog::Subscription(open) => subscriptions::view(scene, open, height),
    })
}

fn notice(p: &Palette, message: &str, action: Option<El>) -> El {
    row()
        .pin(Some(0.0), None, Some(0.0), Some(24.0))
        .justify_center()
        .child(
            row()
                .role("status")
                .h(NOTICE)
                .pl(20.0)
                .pr(if action.is_some() { 8.0 } else { 20.0 })
                .gap(12.0)
                .items_center()
                .radius(NOTICE / 2.0)
                .fill(p.ink)
                .child(text(message).font(theme::BODY_STRONG).color(p.panel))
                .children(action),
        )
}

fn toast(s: &State, p: &Palette) -> Option<El> {
    let toast = s.toast.as_ref()?;
    let undo = toast.undo.map(|undo| {
        let label = s.phrases.texts.common.undo;
        pressable(el().key("undo"), "button", label)
            .h(32.0)
            .px(14.0)
            .center()
            .radius(16.0)
            .fill(p.panel.alpha(0.2))
            .hover_fill(p.panel.alpha(0.3))
            .child(text(label).font(theme::BODY_BOLD).color(p.panel))
            .on_press(move |s: &mut State| s.undo(undo))
    });
    Some(notice(p, &toast.text, undo))
}

fn offline(s: &State, p: &Palette) -> Option<El> {
    (!s.data.online).then(|| notice(p, s.phrases.texts.connection.offline, None))
}
