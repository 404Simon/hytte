use hytte_client::own_zone;
use hytte_client::types::{
    ChangeRole, CreateInvite, Email, GoogleClient, Invite, InviteId, Language, Role, Settings,
    SharedProject, User, UserId,
};
use hytte_texts::{Phrases, fill};
use jiff::Timestamp;

use crate::failure::{Failure, Result};
use crate::google::RETURN_PATH;
use crate::hytte::Hytte;

#[derive(uniffi::Record)]
pub struct Admin {
    pub people: Vec<User>,
    pub invites: Vec<InviteView>,
    pub owners_invite: bool,
    pub projects: Vec<SharedProject>,
    pub google_client: Option<String>,
}

#[derive(uniffi::Record)]
pub struct InviteView {
    pub id: InviteId,
    pub name: String,
    pub until: String,
}

#[uniffi::export]
impl Hytte {
    #[must_use]
    pub fn google_redirect(&self) -> Option<String> {
        self.page(RETURN_PATH)
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn admin(&self, language: Language) -> Result<Admin> {
        let api = self.client.api();
        let loaded = tokio::try_join!(
            api.users(),
            api.invites(),
            api.settings(),
            api.shared_projects(),
            api.google_client()
        );
        let (people, invites, settings, projects, google) = loaded.map_err(Failure::new)?;
        let phrases = Phrases::new(language);
        let invites = invites.into_iter();
        Ok(Admin {
            people,
            invites: invites.map(|invite| invite_view(invite, phrases)).collect(),
            owners_invite: settings.owners_invite_new_people,
            projects,
            google_client: google.client_id,
        })
    }

    pub async fn shared_projects(&self) -> Result<Vec<SharedProject>> {
        let projects = self.client.api().shared_projects().await;
        projects.map_err(Failure::new)
    }

    pub async fn change_user_role(&self, id: UserId, role: Role) -> Result<()> {
        let changed = self
            .client
            .api()
            .change_role(id, &ChangeRole { role })
            .await;
        changed.map_err(Failure::new)
    }

    pub async fn remove_user(&self, id: UserId) -> Result<()> {
        let removed = self.client.api().remove_user(id).await;
        removed.map_err(Failure::new)
    }

    pub async fn password_reset_link(&self, id: UserId) -> Result<Option<String>> {
        let reset = self.client.api().create_password_reset(id).await;
        let token = reset.map_err(Failure::new)?.token;
        Ok(self.page(&format!("/reset-password#{token}")))
    }

    pub async fn invite_person(&self, email: Option<Email>) -> Result<Option<String>> {
        let invited = self.client.api().invite(&CreateInvite { email }).await;
        let token = invited.map_err(Failure::new)?.token;
        Ok(self.page(&format!("/invite#{token}")))
    }

    pub async fn revoke_person_invite(&self, id: InviteId) -> Result<()> {
        let revoked = self.client.api().revoke_invite(id).await;
        revoked.map_err(Failure::new)
    }

    pub async fn let_owners_invite(&self, allowed: bool) -> Result<()> {
        let settings = Settings {
            owners_invite_new_people: allowed,
        };
        let changed = self.client.api().change_settings(&settings).await;
        changed.map_err(Failure::new)
    }

    pub async fn set_google_client(&self, client_id: String, client_secret: String) -> Result<()> {
        let client = GoogleClient {
            client_id,
            client_secret,
        };
        let saved = self.client.api().set_google_client(&client).await;
        saved.map_err(Failure::new)
    }
}

fn invite_view(invite: Invite, phrases: Phrases) -> InviteView {
    let texts = &phrases.texts.admin;
    let expires = Timestamp::from_second(invite.expires_at).unwrap_or_default();
    let day = phrases.dates.long_day(own_zone().local(expires).date());
    InviteView {
        id: invite.id,
        name: invite
            .email
            .map_or_else(|| texts.link_invite.to_owned(), |email| email.0),
        until: fill(texts.until, &[("day", &day)]),
    }
}
