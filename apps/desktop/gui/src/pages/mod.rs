mod admin;
mod inbox;
mod project;
mod settings;

pub use admin::google_client;
pub use inbox::prompt as invite_prompt;

use std::collections::HashSet;
use std::sync::Arc;

use hytte_client::Result;
use hytte_client::types::{
    AccountId, GoogleCalendar, GoogleOverview, Invite, Member, NewsId, ProjectId, ProjectInvite,
    Settings, SharedProject, ShownClient, Subscription, Trash, User,
};
use hytte_desktop_core::Daemon;
use rune::{El, ScrollSpec, col, row, text};

use crate::form::Form;
use crate::icons::Icon;
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{self, FIELD_RADIUS, LARGE_CONTROL, Palette, SMALL_ICON, poster};
use crate::widgets::{error_text, pressable, round_button};

const MARGIN: f32 = 40.0;
const WIDEST: f32 = 1280.0;
const GAP: f32 = 64.0;
const SECTION_GAP: f32 = 40.0;
const TWO_COLUMNS_FROM: f32 = 760.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Admin,
    Inbox,
    Settings,
    Project(ProjectId),
    SharedProject(ProjectId),
}

impl Page {
    pub const NAVIGATION: [Self; 2] = [Self::Inbox, Self::Settings];

    pub fn key(self) -> String {
        match self {
            Self::Admin => "admin".to_owned(),
            Self::Inbox => "inbox".to_owned(),
            Self::Settings => "settings".to_owned(),
            Self::Project(id) => format!("project-{id}"),
            Self::SharedProject(id) => format!("shared-project-{id}"),
        }
    }

    pub fn title(self, s: &State) -> &str {
        let texts = s.phrases.texts;
        match self {
            Self::Admin => texts.admin.title,
            Self::Inbox => texts.inbox.title,
            Self::Settings => texts.settings.title,
            Self::Project(id) => {
                let project = s.data.copy.project(id);
                project.map_or("", |project| s.phrases.project_name(project))
            }
            Self::SharedProject(id) => {
                let pages = s.pages.iter().rev();
                let mut projects =
                    pages.flat_map(|open| open.remote.shared_projects.iter().flatten());
                let project = projects.find(|project| project.id == id);
                project.map_or("", |project| &project.name)
            }
        }
    }
}

pub struct OpenPage {
    pub page: Page,
    pub form: Form,
    pub remote: Remote,
    error: Option<String>,
    read_before: HashSet<NewsId>,
}

#[derive(Default)]
pub struct Remote {
    members: Vec<Member>,
    invites: Vec<ProjectInvite>,
    trash: Option<Trash>,
    people: Vec<User>,
    open_invites: Vec<Invite>,
    settings: Option<Settings>,
    shared_projects: Option<Vec<SharedProject>>,
    google_client: Option<ShownClient>,
    pub subscriptions: Vec<Subscription>,
    pub google: Option<GoogleOverview>,
    pub google_calendars: Option<(AccountId, Vec<GoogleCalendar>)>,
}

impl OpenPage {
    pub fn new(s: &State, page: Page) -> Self {
        let form = match page {
            Page::Admin | Page::Inbox => Form::default(),
            Page::Settings => Form::new(["", ""]),
            Page::Project(_) | Page::SharedProject(_) => Form::new([page.title(s)]),
        };
        let news = s.data.copy.inbox.news.iter();
        Self {
            page,
            form,
            remote: Remote::default(),
            error: None,
            read_before: news.filter(|news| news.read).map(|news| news.id).collect(),
        }
    }
}

impl State {
    pub fn load_page(&mut self) {
        let Some(open) = self.pages.last_mut() else {
            return;
        };
        open.error = None;
        match open.page {
            Page::Admin => admin::load(self),
            Page::Inbox => inbox::mark_read(self),
            Page::Settings => settings::load(self),
            Page::Project(id) => project::load(self, id),
            Page::SharedProject(id) => admin::load_project(self, id),
        }
    }

    fn fetch<T, Work>(
        &self,
        work: impl FnOnce(Arc<Daemon>) -> Work,
        store: impl FnOnce(&mut Remote, T) + Send + 'static,
    ) where
        T: Send + 'static,
        Work: Future<Output = Result<T>> + Send + 'static,
    {
        let page = self.pages.last().map(|open| open.page);
        self.link().run(work, move |s, fetched, _| {
            let phrases = s.phrases;
            let mut pages = s.pages.iter_mut();
            let Some(open) = pages.find(|open| Some(open.page) == page) else {
                return;
            };
            match fetched {
                Ok(content) => store(&mut open.remote, content),
                Err(error) => open.error = Some(phrases.error(&error, &[])),
            }
        });
    }

    fn leave(&mut self, page: Page) {
        if self.pages.pop_if(|open| open.page == page).is_some() {
            self.load_page();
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
        Page::Admin => admin::columns(s, p, open),
        Page::Inbox => inbox::columns(s, p, open),
        Page::Settings => settings::columns(s, p, open),
        Page::Project(id) => project::columns(s, p, open, id),
        Page::SharedProject(id) => admin::project_columns(s, p, open, id),
    };
    let inner = (width - MARGIN * 2.0).min(WIDEST);
    let is_wide = inner >= TWO_COLUMNS_FROM;
    let column = if is_wide { (inner - GAP) / 2.0 } else { inner };
    let back = round_button(
        p,
        "page-back",
        Icon::Back,
        texts.common.back,
        p.panel.alpha(0.0),
    )
    .ml(-10.0)
    .on_press(State::page_back);
    let columns = columns.map(|column_content| column_content.w(column).gap(SECTION_GAP));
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
        .children(
            open.error
                .as_deref()
                .map(|error| error_text(p, error).mt(16.0)),
        )
        .child(
            if is_wide { row() } else { col() }
                .mt(40.0)
                .gap(if is_wide { GAP } else { SECTION_GAP })
                .items_start()
                .children(columns),
        );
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

pub fn soft(p: &Palette, content: &str) -> El {
    text(content).font(theme::BODY).color(p.soft).wrap()
}

fn person(p: &Palette, name: &str, detail: &str, actions: Vec<El>) -> El {
    let line = |content: &str, font, color| text(content).font(font).color(color).truncate();
    row()
        .w_full()
        .gap(8.0)
        .items_center()
        .flex_wrap()
        .child(
            col()
                .grow(1.0)
                .w(160.0)
                .child(line(name, theme::BODY_BOLD, p.ink))
                .child(line(detail, theme::SMALL, p.soft)),
        )
        .child(row().gap(8.0).items_center().children(actions))
}

fn page_link(p: &Palette, page: Page, label: &str) -> El {
    let key = format!("open-{}", page.key());
    link_row(p, &key, label, None).on_press(move |s: &mut State| s.go_to(page))
}

pub fn link_row(p: &Palette, key: &str, label: &str, warning: Option<&str>) -> El {
    let warning = warning.map(|warning| text(warning).font(theme::SMALL).color(p.danger));
    pressable(row().key(key), "link", label)
        .w_full()
        .h(LARGE_CONTROL)
        .px(16.0)
        .gap(12.0)
        .items_center()
        .radius(FIELD_RADIUS)
        .fill(p.hover)
        .hover_fill(p.lifted)
        .child(
            text(label)
                .font(theme::BODY_STRONG)
                .color(p.ink)
                .truncate()
                .grow(1.0)
                .w(0.0),
        )
        .children(warning)
        .child(Icon::ChevronRight.draw(SMALL_ICON).color(p.soft))
}
