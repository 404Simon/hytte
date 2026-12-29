use std::collections::HashMap;

use futures_util::future::join_all;
use hytte_client::types::{
    ChangeProjectRole, CreateProjectInvite, Email, Language, Member, Name, ProjectDetails,
    ProjectId, ProjectInvite, ProjectInviteId, ProjectRole, Sidebar, Trash, UserId,
};
use hytte_client::{Deleted, LocalCopy, OccurrenceId};
use hytte_texts::Phrases;

use crate::failure::{Failure, Result};
use crate::hytte::Hytte;

#[derive(uniffi::Record)]
pub struct Invited {
    pub email: Email,
    pub link: Option<String>,
}

#[derive(uniffi::Record)]
pub struct TrashView {
    pub deleted: Deleted,
    pub title: String,
    pub detail: String,
}

impl Hytte {
    pub(crate) async fn arrange_sidebar(
        &self,
        arrange: impl FnOnce(&LocalCopy) -> Sidebar,
    ) -> Result<()> {
        let sidebar = arrange(&self.client.state().copy);
        let arranged = self.client.arrange_sidebar(sidebar).await;
        arranged.map_err(Failure::new)
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn create_project(&self, name: Name) -> Result<ProjectId> {
        let details = ProjectDetails { name };
        let created = self.client.api().create_project(&details).await;
        Ok(created.map_err(Failure::new)?.id)
    }

    pub async fn rename_project(&self, id: ProjectId, name: Name) -> Result<()> {
        let details = ProjectDetails { name };
        let renamed = self.client.api().rename_project(id, &details).await;
        renamed.map_err(Failure::new)
    }

    pub async fn delete_project(&self, id: ProjectId) -> Result<()> {
        let deleted = self.client.api().delete_project(id).await;
        deleted.map_err(Failure::new)
    }

    pub async fn list_project(&self, id: ProjectId, is_listed: bool) -> Result<()> {
        self.arrange_sidebar(|copy| {
            let mut sidebar = copy.sidebar.clone();
            list(&mut sidebar.hidden_projects, id, is_listed);
            sidebar
        })
        .await
    }

    pub async fn place_project(&self, id: ProjectId, position: u16) -> Result<()> {
        self.arrange_sidebar(|copy| copy.with_project_at(id, position.into()))
            .await
    }

    pub async fn members(&self, project: ProjectId) -> Result<Vec<Member>> {
        let members = self.client.api().members(project).await;
        members.map_err(Failure::new)
    }

    pub async fn all_members(&self) -> HashMap<ProjectId, Vec<Member>> {
        let projects = self.client.state().copy.projects.clone();
        let shared = projects.iter().filter(|project| !project.is_personal());
        let members = shared.map(async |project| {
            let id = project.id();
            Some((id, self.client.api().members(id).await.ok()?))
        });
        join_all(members).await.into_iter().flatten().collect()
    }

    pub async fn change_role(
        &self,
        project: ProjectId,
        user: UserId,
        role: ProjectRole,
    ) -> Result<()> {
        let role = ChangeProjectRole { role };
        let changed = self.client.api().change_member(project, user, &role).await;
        changed.map_err(Failure::new)
    }

    pub async fn remove_member(&self, project: ProjectId, user: UserId) -> Result<()> {
        let removed = self.client.api().remove_member(project, user).await;
        removed.map_err(Failure::new)
    }

    pub async fn project_invites(&self, project: ProjectId) -> Result<Vec<ProjectInvite>> {
        let invites = self.client.api().project_invites(project).await;
        invites.map_err(Failure::new)
    }

    pub async fn invite(
        &self,
        project: ProjectId,
        email: Email,
        role: ProjectRole,
    ) -> Result<Invited> {
        let invite = CreateProjectInvite { email, role };
        let api = self.client.api();
        let invited = api.invite_to_project(project, &invite).await;
        let invited = invited.map_err(Failure::new)?;
        let link = invited
            .token
            .and_then(|token| self.page(&format!("/invite#{token}")));
        Ok(Invited {
            email: invited.email,
            link,
        })
    }

    pub async fn revoke_invite(&self, project: ProjectId, invite: ProjectInviteId) -> Result<()> {
        let api = self.client.api();
        let revoked = api.revoke_project_invite(project, invite).await;
        revoked.map_err(Failure::new)
    }

    pub async fn trash(&self, project: ProjectId, language: Language) -> Result<Vec<TrashView>> {
        let trash = self.client.api().trash(project).await;
        let trash = trash.map_err(Failure::new)?;
        Ok(trash_views(project, trash, Phrases::new(language)))
    }
}

pub fn list<Id: PartialEq>(hidden: &mut Vec<Id>, id: Id, is_listed: bool) {
    hidden.retain(|other| *other != id);
    if !is_listed {
        hidden.push(id);
    }
}

fn trash_views(project: ProjectId, trash: Trash, phrases: Phrases) -> Vec<TrashView> {
    let calendars = trash.calendars.into_iter().map(|calendar| TrashView {
        deleted: Deleted::Calendar(project, calendar.id),
        title: calendar.name.0,
        detail: phrases.texts.calendars.title.to_owned(),
    });
    let events = trash.events.into_iter().map(|event| TrashView {
        deleted: Deleted::Event(event.id),
        title: event.title.0,
        detail: phrases.dates.long_date(event.first_day),
    });
    let occurrences = trash.occurrences.into_iter().map(|occurrence| TrashView {
        deleted: Deleted::Occurrence(OccurrenceId {
            event: occurrence.event_id,
            date: occurrence.date,
        }),
        title: occurrence.title.0,
        detail: phrases.dates.long_date(occurrence.date),
    });
    calendars.chain(events).chain(occurrences).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_again_leaves_no_trace() {
        let mut hidden = vec![1];
        list(&mut hidden, 2, false);
        list(&mut hidden, 2, false);
        assert_eq!(hidden, [1, 2]);
        list(&mut hidden, 1, true);
        assert_eq!(hidden, [2]);
    }
}
