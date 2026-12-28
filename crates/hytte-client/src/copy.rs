use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::Hash;
use std::sync::Arc;

use hytte_api::{
    Access, Calendar, CalendarId, Inbox, ProjectChanges, ProjectId, ProjectKind, ProjectRole,
    Sidebar, SyncedEvent,
};
use hytte_core::{Date, Exception};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::occurrence::Occurrence;

#[derive(Clone, Debug, Default)]
pub struct LocalCopy {
    pub projects: Vec<Arc<Project>>,
    pub inbox: Inbox,
    pub sidebar: Sidebar,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub details: hytte_api::Project,
    pub calendars: Vec<Arc<Calendar>>,
    pub events: Vec<Arc<Event>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "SyncedEvent", into = "SyncedEvent")]
pub struct Event {
    pub data: SyncedEvent,
    pub(crate) exceptions: BTreeMap<Date, Exception>,
}

impl From<Event> for SyncedEvent {
    fn from(event: Event) -> Self {
        event.data
    }
}

impl From<SyncedEvent> for Event {
    fn from(data: SyncedEvent) -> Self {
        let exceptions = data
            .exceptions
            .iter()
            .filter_map(|exception| {
                let kind = if exception.cancelled {
                    Exception::Cancelled
                } else {
                    Exception::Moved(exception.changes.span.clone()?)
                };
                Some((exception.date, kind))
            })
            .collect();
        Self { data, exceptions }
    }
}

impl LocalCopy {
    #[must_use]
    pub fn project(&self, id: ProjectId) -> Option<&Arc<Project>> {
        self.projects.iter().find(|project| project.id() == id)
    }

    #[must_use]
    pub fn inbox_count(&self) -> usize {
        let Inbox {
            event_invites,
            news,
            project_invites,
        } = &self.inbox;
        let unread = news.iter().filter(|news| !news.read).count();
        project_invites.len() + event_invites.len() + unread
    }

    #[must_use]
    pub fn listed_projects(&self) -> Vec<Arc<Project>> {
        self.sorted_projects()
            .iter()
            .filter(|project| !self.sidebar.hidden_projects.contains(&project.id()))
            .map(|project| {
                project.with_calendars(|calendar| {
                    !self.sidebar.hidden_calendars.contains(&calendar.id)
                })
            })
            .collect()
    }

    #[must_use]
    pub fn with_project_at(&self, project: ProjectId, position: usize) -> Sidebar {
        let projects = self.listed_projects();
        let listed = projects.iter().map(|project| project.id());
        Sidebar {
            project_order: with_item_at(&self.sidebar.project_order, listed, project, position),
            ..self.sidebar.clone()
        }
    }

    #[must_use]
    pub fn with_calendar_at(
        &self,
        project: ProjectId,
        calendar: CalendarId,
        position: usize,
    ) -> Sidebar {
        let projects = self.listed_projects();
        let project = projects.iter().filter(|listed| listed.id() == project);
        let calendars = project.flat_map(|project| &project.calendars);
        let listed = calendars.map(|calendar| calendar.id);
        Sidebar {
            calendar_order: with_item_at(&self.sidebar.calendar_order, listed, calendar, position),
            ..self.sidebar.clone()
        }
    }

    #[must_use]
    pub fn editable_projects(&self) -> Vec<Arc<Project>> {
        self.sorted_projects()
            .iter()
            .map(|project| project.with_calendars(|calendar| project.takes_events(calendar)))
            .collect()
    }

    #[must_use]
    pub fn targets_of(&self, occurrence: &Occurrence) -> Vec<Arc<Project>> {
        let current = &occurrence.source.calendar;
        let subscription = |calendar: &Calendar| Some(calendar.subscription.as_ref()?.id);
        let is_target = |calendar: &Calendar| {
            calendar.id == current.id
                || subscription(calendar).is_none_or(|id| Some(id) != subscription(current))
        };
        self.editable_projects()
            .iter()
            .map(|project| project.with_calendars(is_target))
            .collect()
    }

    #[must_use]
    pub fn default_calendar(&self) -> Option<Arc<Calendar>> {
        let projects = self.editable_projects();
        let mut calendars = projects.iter().flat_map(|project| {
            project
                .calendars
                .iter()
                .map(move |calendar| (project.id(), calendar))
        });
        let is_listed = |(project, calendar): &(ProjectId, &Arc<Calendar>)| {
            !self.sidebar.hidden_projects.contains(project)
                && !self.sidebar.hidden_calendars.contains(&calendar.id)
        };
        calendars
            .clone()
            .find(is_listed)
            .or_else(|| calendars.next())
            .map(|(_, calendar)| Arc::clone(calendar))
    }

    #[must_use]
    pub fn sorted_projects(&self) -> Vec<Arc<Project>> {
        let mut projects: Vec<_> = self
            .projects
            .iter()
            .map(|project| {
                let mut calendars = project.calendars.clone();
                calendars.sort_by_cached_key(|calendar| {
                    let position = position_in(&self.sidebar.calendar_order, &calendar.id);
                    (position, calendar.name.to_lowercase())
                });
                Arc::new(Project {
                    calendars,
                    ..Project::clone(project)
                })
            })
            .collect();
        projects.sort_by_cached_key(|project| {
            let position = position_in(&self.sidebar.project_order, &project.id());
            let name = project.shared_name().map(str::to_lowercase);
            (position, name)
        });
        projects
    }
}

fn with_item_at<Id: Copy + PartialEq>(
    order: &[Id],
    listed: impl Iterator<Item = Id>,
    item: Id,
    position: usize,
) -> Vec<Id> {
    let mut moved: Vec<_> = listed.filter(|id| *id != item).collect();
    moved.insert(position.min(moved.len()), item);
    let others = order.iter().filter(|id| !moved.contains(id)).copied();
    let others: Vec<_> = others.collect();
    moved.extend(others);
    moved
}

fn position_in<Id: PartialEq>(order: &[Id], id: &Id) -> usize {
    order
        .iter()
        .position(|other| other == id)
        .unwrap_or(order.len())
}

impl Project {
    #[must_use]
    pub const fn id(&self) -> ProjectId {
        self.details.id
    }

    #[must_use]
    pub const fn is_personal(&self) -> bool {
        matches!(self.details.kind, ProjectKind::Personal)
    }

    #[must_use]
    pub fn shared_name(&self) -> Option<&str> {
        match &self.details.kind {
            ProjectKind::Personal => None,
            ProjectKind::Shared(name) => Some(name),
        }
    }

    #[must_use]
    pub fn is_owner(&self) -> bool {
        self.details.role == ProjectRole::Owner
    }

    #[must_use]
    pub fn is_managed(&self) -> bool {
        self.details.role != ProjectRole::Viewer
    }

    #[must_use]
    pub fn takes_events(&self, calendar: &Calendar) -> bool {
        let editable = calendar
            .subscription
            .as_ref()
            .is_none_or(|subscription| subscription.access == Access::Edit);
        self.is_managed() && editable
    }

    #[must_use]
    pub fn with_calendars(self: &Arc<Self>, keep: impl Fn(&Calendar) -> bool) -> Arc<Self> {
        if self.calendars.iter().all(|calendar| keep(calendar)) {
            return Arc::clone(self);
        }
        let mut project = Self::clone(self);
        project.calendars.retain(|calendar| keep(calendar));
        Arc::new(project)
    }

    pub(crate) fn changed(
        details: hytte_api::Project,
        known: Option<&Self>,
        changes: ProjectChanges,
    ) -> Self {
        let removed: HashSet<Uuid> = changes.removed.into_iter().collect();
        let (calendars, events) = known.map_or((&[][..], &[][..]), |known| {
            (&known.calendars[..], &known.events[..])
        });
        Self {
            details: hytte_api::Project {
                revision: changes.revision,
                ..details
            },
            calendars: merge(
                calendars,
                changes.calendars.into_iter().map(Arc::new),
                |calendar| calendar.id,
                &removed,
            ),
            events: merge(
                events,
                changes
                    .events
                    .into_iter()
                    .map(|event| Arc::new(event.into())),
                |event| event.data.id,
                &removed,
            ),
        }
    }
}

fn merge<T, Id: Copy + Eq + Hash + Into<Uuid>>(
    known: &[Arc<T>],
    changed: impl Iterator<Item = Arc<T>>,
    id: impl Fn(&T) -> Id,
    removed: &HashSet<Uuid>,
) -> Vec<Arc<T>> {
    let mut items: Vec<_> = known.to_vec();
    let mut positions: HashMap<Id, usize> = items
        .iter()
        .enumerate()
        .map(|(position, item)| (id(item), position))
        .collect();
    for item in changed {
        let position = *positions.entry(id(&item)).or_insert(items.len());
        match items.get_mut(position) {
            Some(known) => *known = item,
            None => items.push(item),
        }
    }
    items.retain(|item| !removed.contains(&id(item).into()));
    items
}
