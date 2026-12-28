use hytte_client::Theme;
use rune::{Cx, El, el, row, text};

use crate::state::State;
use crate::theme::{self, PANEL_RADIUS, Palette};
use crate::{calendar, event_sheet, login, sidebar};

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
    root.child(signed_in(&scene, width, height))
        .children(day_dialog(&scene, height))
        .children(covering_sheet(&scene, height))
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
                .child(calendar::view(scene, main, inner, sidebar::is_wide(width))),
        )
        .children(dock)
}

fn covering_sheet(scene: &Scene, height: f32) -> Option<El> {
    let opened = scene.state.opened.as_ref().filter(|_| !scene.docked)?;
    Some(event_sheet::covering(scene, opened, height))
}

fn day_dialog(scene: &Scene, height: f32) -> Option<El> {
    let day = scene.state.opened_day?;
    Some(calendar::day_dialog(scene, day, height))
}

fn notice(p: &Palette, message: &str) -> El {
    row()
        .pin(Some(0.0), None, Some(0.0), Some(24.0))
        .justify_center()
        .child(
            el().role("status")
                .h(NOTICE)
                .px(20.0)
                .center()
                .radius(NOTICE / 2.0)
                .fill(p.ink)
                .child(text(message).font(theme::BODY_STRONG).color(p.panel)),
        )
}

fn toast(s: &State, p: &Palette) -> Option<El> {
    let toast = s.toast.as_ref()?;
    Some(notice(p, &toast.text))
}

fn offline(s: &State, p: &Palette) -> Option<El> {
    (!s.data.online).then(|| notice(p, s.phrases.texts.connection.offline))
}
