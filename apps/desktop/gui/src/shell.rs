use hytte_client::{Panel, Theme};
use rune::{Cx, El, el, row, text};

use crate::icons::Icon;
use crate::panels::{GAP, Layout, SLIDE};
use crate::state::{Dialog, State, View};
use crate::theme::{self, PANEL_RADIUS, Palette};
use crate::widgets::{pressable, round_button};
use crate::{
    calendar, calendar_dialog, confirm, delete, editor, event_sheet, google, import, invite,
    invite_person, login, new_project, pages, popup, reminders, search, shared_link, sidebar,
    subscriptions,
};

const NOTICE: f32 = 48.0;

pub struct Scene<'a> {
    pub state: &'a State,
    pub palette: Palette,
    pub layout: Layout,
    pub has_agenda: bool,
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
    let root = el()
        .size(width, height)
        .fill(p.side)
        .on_layout(|s: &mut State, [_, _, width, _]| s.resize(width));
    if s.data.session.is_none() {
        return root
            .child(login::view(s, &p, width, height))
            .children(toast(s, &p));
    }
    let layout = Layout::new(width, &s.data.preferences.panels);
    let has_agenda = layout.has_agenda && offers_agenda(s);
    let scene = Scene {
        state: s,
        palette: p,
        layout,
        has_agenda,
        docked: layout.is_wide() || has_agenda,
    };
    import::accept_drops(root)
        .child(signed_in(&scene, width, height))
        .children(covering_sheet(&scene, height))
        .children(dialog(&scene, width, height).or_else(|| pages::invite_prompt(&scene, height)))
        .children(s.popup.as_ref().map(|popup| popup::view(s, &p, popup)))
        .children(toast(s, &p).or_else(|| offline(s, &p)))
}

fn offers_agenda(s: &State) -> bool {
    s.pages.is_empty() && s.view != View::Agenda
}

fn signed_in(scene: &Scene, width: f32, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        layout,
        has_agenda,
        docked,
    } = scene;
    let inner = height - GAP * 2.0;
    let opened = s.opened.as_ref().filter(|_| *docked);
    let agenda = has_agenda.then(|| {
        let panel = calendar::agenda_panel(scene, layout.side, inner).key("agenda-panel");
        if opened.is_some() {
            panel.inert()
        } else {
            panel
        }
    });
    let sheet = opened.map(|opened| {
        event_sheet::view(scene, opened, layout.side, inner)
            .key("sheet")
            .absolute(0.0, 0.0)
    });
    let side = if agenda.is_some() || sheet.is_some() {
        layout.side + GAP
    } else {
        0.0
    };
    let navigation = layout.navigation();
    let main = width - navigation - side - GAP;
    let content = el()
        .key("main")
        .absolute(navigation, GAP)
        .size(main, inner)
        .clip_rounded(PANEL_RADIUS)
        .fill(p.panel)
        .child(s.pages.last().map_or_else(
            || calendar::view(scene, main, inner),
            |open| pages::view(scene, open, main, inner),
        ));
    let slot = el()
        .key("side")
        .pin(None, Some(GAP), Some(GAP), None)
        .paint_order(1)
        .h(inner)
        .animated_width(side, SLIDE)
        .clip_x()
        .fill(p.side)
        .child(
            el().absolute(GAP, 0.0)
                .size(layout.side, inner)
                .children(agenda)
                .children(sheet),
        );
    let toggle = (offers_agenda(s) && opened.is_none()).then(|| agenda_toggle(scene));
    el().size(width, height)
        .child(sidebar::view(scene, height).paint_order(1))
        .child(content)
        .child(slot)
        .children(toggle)
}

fn agenda_toggle(scene: &Scene) -> El {
    let Scene {
        state: s,
        palette: p,
        has_agenda,
        ..
    } = scene;
    let fill = p.panel.alpha(if *has_agenda { 0.0 } else { 0.8 });
    let label = s.phrases.texts.calendar.next;
    round_button(p, "toggle-agenda", Icon::PanelRight, label, fill)
        .help_keys(["D"])
        .expanded(*has_agenda)
        .pin(None, Some(GAP + 14.0), Some(GAP + 16.0), None)
        .paint_order(2)
        .on_press(|s: &mut State| s.toggle_panel(Panel::Agenda))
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
