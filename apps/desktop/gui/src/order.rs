use hytte_client::LocalCopy;
use hytte_client::types::{CalendarId, ProjectId, Sidebar};
use hytte_texts::fill;
use rune::{Cursor, DragPayload, El, Key, KeyEvent, LiveRegion, PayloadHover, Tx, el};

use crate::icons::Icon;
use crate::state::State;
use crate::theme::{Palette, SMALL_ICON};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Project(ProjectId),
    Calendar(ProjectId, CalendarId),
}

impl Item {
    fn is_beside(self, other: Self) -> bool {
        match (self, other) {
            (Self::Project(_), Self::Project(_)) => true,
            (Self::Calendar(project, _), Self::Calendar(other, _)) => project == other,
            _ => false,
        }
    }

    fn position(self, copy: &LocalCopy) -> Option<usize> {
        let projects = copy.listed_projects();
        let find = |id| projects.iter().position(|project| project.id() == id);
        match self {
            Self::Project(id) => find(id),
            Self::Calendar(project, id) => {
                let calendars = &projects.get(find(project)?)?.calendars;
                calendars.iter().position(|calendar| calendar.id == id)
            }
        }
    }

    fn moved_to(self, position: usize, copy: &LocalCopy) -> Sidebar {
        match self {
            Self::Project(id) => copy.with_project_at(id, position),
            Self::Calendar(project, id) => copy.with_calendar_at(project, id, position),
        }
    }

    fn key(self) -> String {
        match self {
            Self::Project(id) => format!("move-{id}"),
            Self::Calendar(_, id) => format!("move-{id}"),
        }
    }
}

pub fn handle(s: &State, p: &Palette, item: Item, name: &str) -> El {
    let label = fill(s.phrases.texts.sidebar.r#move, &[("name", name)]);
    let announced = name.to_owned();
    el().key(item.key())
        .role("button")
        .help(label.clone())
        .label(label)
        .focusable(true)
        .cursor(Cursor::Grab)
        .size(28.0, 32.0)
        .center()
        .child(
            Icon::Grip
                .draw(SMALL_ICON)
                .color(p.side.alpha(0.0))
                .group_color(p.soft),
        )
        .drag_payload(item)
        .drag_preview_label(name)
        .on_key(move |s: &mut State, event: &KeyEvent, tx: &mut Tx| {
            let Some(position) = item.position(&s.data.copy) else {
                return false;
            };
            let position = match event.key {
                Key::Up => position.checked_sub(1),
                Key::Down => Some(position + 1),
                _ => return false,
            };
            if let Some(position) = position {
                s.place(item, position);
                s.announce_position(item, &announced, tx);
            }
            true
        })
}

pub fn target(s: &State, p: &Palette, item: Item, row: El) -> El {
    let row = if s.drop_target == Some(item) {
        row.fill(p.lifted)
    } else {
        row
    };
    row.accepts_payload(move |_: &State, payload: &DragPayload| {
        let dragged = payload.downcast_ref::<Item>();
        dragged.is_some_and(|dragged| dragged.is_beside(item))
    })
    .on_payload_hover(move |s: &mut State, hover: &PayloadHover, _: &mut Tx| {
        if hover.over() {
            s.drop_target = Some(item);
        } else {
            s.drop_target.take_if(|target| *target == item);
        }
    })
    .on_payload_drop_as(move |s: &mut State, dragged: &Item, _, _: &mut Tx| {
        if let Some(position) = item.position(&s.data.copy) {
            s.place(*dragged, position);
        }
    })
}

impl State {
    fn place(&mut self, item: Item, position: usize) {
        let arranged = item.moved_to(position, &self.data.copy);
        if arranged != self.data.copy.sidebar {
            self.arrange_sidebar(|sidebar| *sidebar = arranged);
        }
    }

    fn announce_position(&self, item: Item, name: &str, tx: &mut Tx) {
        if let Some(position) = item.position(&self.data.copy) {
            let position = (position + 1).to_string();
            let text = self.phrases.texts.sidebar.position;
            let text = fill(text, &[("name", name), ("position", &position)]);
            tx.announce(text, LiveRegion::Polite);
        }
    }
}
