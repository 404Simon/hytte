mod inbox;
mod settings;

use std::collections::HashSet;

use hytte_client::types::NewsId;
use rune::{El, ScrollSpec, col, row, text};

use crate::form::Form;
use crate::icons::Icon;
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{self, Palette, poster};
use crate::widgets::round_button;

const MARGIN: f32 = 40.0;
const WIDEST: f32 = 1280.0;
const GAP: f32 = 64.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Inbox,
    Settings,
}

impl Page {
    pub const NAVIGATION: [Self; 2] = [Self::Inbox, Self::Settings];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Settings => "settings",
        }
    }

    pub const fn title(self, s: &State) -> &str {
        let texts = s.phrases.texts;
        match self {
            Self::Inbox => texts.inbox.title,
            Self::Settings => texts.settings.title,
        }
    }
}

pub struct OpenPage {
    pub page: Page,
    pub form: Form,
    read_before: HashSet<NewsId>,
}

impl OpenPage {
    pub fn new(s: &State, page: Page) -> Self {
        let form = match page {
            Page::Inbox => Form::default(),
            Page::Settings => Form::new(["", ""]),
        };
        let news = s.data.copy.inbox.news.iter();
        Self {
            page,
            form,
            read_before: news.filter(|news| news.read).map(|news| news.id).collect(),
        }
    }
}

impl State {
    pub fn load_page(&mut self) {
        match self.pages.last().map(|open| open.page) {
            Some(Page::Inbox) => inbox::mark_read(self),
            Some(Page::Settings) | None => {}
        }
    }

    pub fn page_back(&mut self) {
        self.pages.pop();
        self.load_page();
    }
}

pub fn view(scene: &Scene, open: &OpenPage, width: f32, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = s.phrases.texts;
    let title = open.page.title(s);
    let columns = match open.page {
        Page::Inbox => inbox::columns(s, p, open),
        Page::Settings => settings::columns(s, p, open),
    };
    let inner = (width - MARGIN * 2.0).min(WIDEST);
    let column = (inner - GAP) / 2.0;
    let back = round_button(
        p,
        "page-back",
        Icon::Back,
        texts.common.back,
        p.panel.alpha(0.0),
    )
    .ml(-10.0)
    .on_press(State::page_back);
    let columns = columns.map(|column_content| column_content.w(column).gap(40.0));
    let content = col()
        .w(inner)
        .pt(24.0)
        .pb(64.0)
        .items_start()
        .child(back)
        .child(
            text(title)
                .role("heading")
                .font(poster(72.0))
                .color(p.ink)
                .wrap()
                .mt(16.0),
        )
        .child(row().mt(40.0).gap(GAP).items_start().children(columns));
    col()
        .key(format!("page-{}", open.page.key()))
        .role("main")
        .size(width, height)
        .items_center()
        .scroll(ScrollSpec::default())
        .child(content)
}

fn section(p: &Palette, title: &str, action: Option<El>, content: El) -> El {
    let header = row()
        .w_full()
        .min_h(40.0)
        .items_center()
        .justify_between()
        .child(text(title).role("heading").font(poster(36.0)).color(p.ink))
        .children(action);
    col()
        .key(format!("section-{title}"))
        .w_full()
        .gap(16.0)
        .child(header)
        .child(content)
}

fn soft(p: &Palette, content: &str) -> El {
    text(content).font(theme::BODY).color(p.soft).wrap()
}
