use std::time::Duration;

use hytte_api::{
    AcceptInvite, AccountId, AddCalendar, AddedCalendar, Calendar, CalendarDetails, CalendarId,
    ChangeEvent, ChangeFollowing, ChangePassword, ChangeProfile, ChangeProjectRole, ChangeRole,
    Changes, ConnectedAccount, CreateEvent, CreateInvite, CreateProjectInvite, CreateSubscription,
    CreatedInvite, CreatedProjectInvite, CreatedReset, Email, EventId, FinishLogin, ForgotPassword,
    GiveAnswer, GoogleCalendar, GoogleClient, GoogleOverview, Inbox, Invite, InviteDetails,
    InviteId, InviteToken, LinkDetails, LoginRequest, LoginResponse, MarkRead, Member, Preferences,
    Project, ProjectChanges, ProjectDetails, ProjectId, ProjectInvite, ProjectInviteId, Reminders,
    ResetPassword, Settings, SharedProject, ShownClient, Sidebar, StartLogin, StartedLogin,
    Subscription, SubscriptionDetails, SubscriptionId, Trash, User, UserId,
};
use hytte_core::Date;
use reqwest::{Method, RequestBuilder, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{Error, Result};
use crate::server::ServerAddress;

const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug)]
pub struct Api {
    http: reqwest::Client,
    server: ServerAddress,
    token: Option<String>,
}

impl Api {
    pub(crate) const fn new(
        http: reqwest::Client,
        server: ServerAddress,
        token: Option<String>,
    ) -> Self {
        Self {
            http,
            server,
            token,
        }
    }

    #[must_use]
    pub const fn server(&self) -> &ServerAddress {
        &self.server
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let request = self.http.request(method, self.server.endpoint(path));
        match &self.token {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        read(self.request(Method::GET, path)).await
    }

    async fn post<T: DeserializeOwned>(&self, path: &str, body: &impl Serialize) -> Result<T> {
        read(self.request(Method::POST, path).json(body)).await
    }

    async fn call(&self, method: Method, path: &str) -> Result<()> {
        finish(self.request(method, path)).await
    }

    async fn write(&self, method: Method, path: &str, body: &impl Serialize) -> Result<()> {
        finish(self.request(method, path).json(body)).await
    }

    pub(crate) async fn live(&self) -> Result<Response> {
        send(self.request(Method::GET, "/live")).await
    }
}

async fn send(request: RequestBuilder) -> Result<Response> {
    let response = request.send().await.map_err(Error::Offline)?;
    if response.status().is_success() {
        Ok(response)
    } else {
        Err(Error::refused(&response))
    }
}

async fn finish(request: RequestBuilder) -> Result<()> {
    send(request.timeout(TIMEOUT)).await?;
    Ok(())
}

async fn read<T: DeserializeOwned>(request: RequestBuilder) -> Result<T> {
    let response = send(request.timeout(TIMEOUT)).await?;
    let body = response.bytes().await.map_err(Error::Offline)?;
    serde_json::from_slice(&body).map_err(Error::Unreadable)
}

impl Api {
    pub async fn log_in(&self, request: &LoginRequest) -> Result<LoginResponse> {
        self.post("/auth/login", request).await
    }

    pub async fn log_out(&self) -> Result<()> {
        self.call(Method::POST, "/auth/logout").await
    }

    pub async fn me(&self) -> Result<User> {
        self.get("/auth/me").await
    }

    pub async fn change_profile(&self, profile: &ChangeProfile) -> Result<()> {
        self.write(Method::PATCH, "/auth/me", profile).await
    }

    pub async fn change_password(&self, change: &ChangePassword) -> Result<()> {
        self.write(Method::POST, "/auth/password", change).await
    }

    pub async fn forgot_password(&self, email: Email) -> Result<()> {
        let body = ForgotPassword { email };
        self.write(Method::POST, "/auth/password/forgot", &body)
            .await
    }

    pub async fn reset_password(&self, reset: &ResetPassword) -> Result<LoginResponse> {
        self.post("/auth/password/reset", reset).await
    }

    pub async fn look_up_invite(&self, token: &InviteToken) -> Result<InviteDetails> {
        self.post("/invites/lookup", token).await
    }

    pub async fn accept_invite(&self, invite: &AcceptInvite) -> Result<LoginResponse> {
        self.post("/invites/accept", invite).await
    }

    pub async fn claim_invite(&self, token: &InviteToken) -> Result<()> {
        self.write(Method::POST, "/invites/claim", token).await
    }
}

impl Api {
    pub async fn projects(&self) -> Result<Vec<Project>> {
        self.get("/projects").await
    }

    pub async fn changes(&self, id: ProjectId, since: i64) -> Result<ProjectChanges> {
        self.get(&format!("/projects/{id}/changes?since={since}"))
            .await
    }

    pub async fn create_project(&self, details: &ProjectDetails) -> Result<Project> {
        self.post("/projects", details).await
    }

    pub async fn rename_project(&self, id: ProjectId, details: &ProjectDetails) -> Result<()> {
        self.write(Method::PATCH, &format!("/projects/{id}"), details)
            .await
    }

    pub async fn delete_project(&self, id: ProjectId) -> Result<()> {
        self.call(Method::DELETE, &format!("/projects/{id}")).await
    }

    pub async fn members(&self, id: ProjectId) -> Result<Vec<Member>> {
        self.get(&format!("/projects/{id}/members")).await
    }

    pub async fn change_member(
        &self,
        id: ProjectId,
        user: UserId,
        role: &ChangeProjectRole,
    ) -> Result<()> {
        let path = format!("/projects/{id}/members/{user}");
        self.write(Method::PATCH, &path, role).await
    }

    pub async fn remove_member(&self, id: ProjectId, user: UserId) -> Result<()> {
        self.call(Method::DELETE, &format!("/projects/{id}/members/{user}"))
            .await
    }

    pub async fn project_invites(&self, id: ProjectId) -> Result<Vec<ProjectInvite>> {
        self.get(&format!("/projects/{id}/invites")).await
    }

    pub async fn invite_to_project(
        &self,
        id: ProjectId,
        invite: &CreateProjectInvite,
    ) -> Result<CreatedProjectInvite> {
        self.post(&format!("/projects/{id}/invites"), invite).await
    }

    pub async fn revoke_project_invite(
        &self,
        id: ProjectId,
        invite: ProjectInviteId,
    ) -> Result<()> {
        self.call(Method::DELETE, &format!("/projects/{id}/invites/{invite}"))
            .await
    }

    pub async fn accept_project_invite(&self, id: ProjectInviteId) -> Result<()> {
        self.call(Method::POST, &format!("/project-invites/{id}/accept"))
            .await
    }

    pub async fn decline_project_invite(&self, id: ProjectInviteId) -> Result<()> {
        self.call(Method::POST, &format!("/project-invites/{id}/decline"))
            .await
    }

    pub async fn trash(&self, id: ProjectId) -> Result<Trash> {
        self.get(&format!("/projects/{id}/trash")).await
    }

    pub async fn sidebar(&self) -> Result<Sidebar> {
        self.get("/sidebar").await
    }

    pub async fn arrange_sidebar(&self, sidebar: &Sidebar) -> Result<()> {
        self.write(Method::PUT, "/sidebar", sidebar).await
    }

    pub async fn inbox(&self) -> Result<Inbox> {
        self.get("/inbox").await
    }

    pub async fn mark_read(&self, until: &MarkRead) -> Result<()> {
        self.write(Method::POST, "/inbox/read", until).await
    }
}

impl Api {
    pub async fn create_calendar(
        &self,
        project: ProjectId,
        details: &CalendarDetails,
    ) -> Result<Calendar> {
        self.post(&format!("/projects/{project}/calendars"), details)
            .await
    }

    pub async fn change_calendar(
        &self,
        project: ProjectId,
        id: CalendarId,
        details: &CalendarDetails,
    ) -> Result<()> {
        let path = format!("/projects/{project}/calendars/{id}");
        self.write(Method::PUT, &path, details).await
    }

    pub async fn delete_calendar(&self, project: ProjectId, id: CalendarId) -> Result<()> {
        let path = format!("/projects/{project}/calendars/{id}");
        self.call(Method::DELETE, &path).await
    }

    pub async fn restore_calendar(&self, project: ProjectId, id: CalendarId) -> Result<()> {
        let path = format!("/projects/{project}/calendars/{id}/restore");
        self.call(Method::POST, &path).await
    }

    pub async fn set_preferences(
        &self,
        project: ProjectId,
        id: CalendarId,
        preferences: &Preferences,
    ) -> Result<()> {
        let path = format!("/projects/{project}/calendars/{id}/preferences");
        self.write(Method::PUT, &path, preferences).await
    }
}

impl Api {
    pub async fn create_event(&self, event: &CreateEvent) -> Result<()> {
        self.write(Method::POST, "/events", event).await
    }

    pub async fn change_event(&self, id: EventId, changes: &ChangeEvent) -> Result<()> {
        self.write(Method::PATCH, &format!("/events/{id}"), changes)
            .await
    }

    pub async fn change_occurrence(
        &self,
        id: EventId,
        date: Date,
        changes: &Changes,
    ) -> Result<()> {
        let path = format!("/events/{id}/occurrences/{date}");
        self.write(Method::PATCH, &path, changes).await
    }

    pub async fn change_following(
        &self,
        id: EventId,
        date: Date,
        changes: &ChangeFollowing,
    ) -> Result<()> {
        let path = format!("/events/{id}/following/{date}");
        self.write(Method::PATCH, &path, changes).await
    }

    pub async fn delete_event(&self, id: EventId) -> Result<()> {
        self.call(Method::DELETE, &format!("/events/{id}")).await
    }

    pub async fn delete_occurrence(&self, id: EventId, date: Date) -> Result<()> {
        self.call(Method::DELETE, &format!("/events/{id}/occurrences/{date}"))
            .await
    }

    pub async fn delete_following(&self, id: EventId, date: Date, new_id: EventId) -> Result<()> {
        let path = format!("/events/{id}/following/{date}?newId={new_id}");
        self.call(Method::DELETE, &path).await
    }

    pub async fn restore_event(&self, id: EventId) -> Result<()> {
        self.call(Method::POST, &format!("/events/{id}/restore"))
            .await
    }

    pub async fn restore_occurrence(&self, id: EventId, date: Date) -> Result<()> {
        let path = format!("/events/{id}/occurrences/{date}/restore");
        self.call(Method::POST, &path).await
    }

    pub async fn answer(&self, id: EventId, date: Option<Date>, answer: &GiveAnswer) -> Result<()> {
        let path = match date {
            Some(date) => format!("/events/{id}/occurrences/{date}/answer"),
            None => format!("/events/{id}/answer"),
        };
        self.write(Method::PUT, &path, answer).await
    }

    pub async fn set_reminders(&self, id: EventId, reminders: &Reminders) -> Result<()> {
        self.write(Method::PUT, &format!("/events/{id}/reminders"), reminders)
            .await
    }

    pub async fn reset_reminders(&self, id: EventId) -> Result<()> {
        self.call(Method::DELETE, &format!("/events/{id}/reminders"))
            .await
    }
}

impl Api {
    pub async fn subscriptions(&self) -> Result<Vec<Subscription>> {
        self.get("/subscriptions").await
    }

    pub async fn subscribe(&self, subscription: &CreateSubscription) -> Result<()> {
        self.write(Method::POST, "/subscriptions", subscription)
            .await
    }

    pub async fn change_subscription(
        &self,
        id: SubscriptionId,
        details: &SubscriptionDetails,
    ) -> Result<()> {
        self.write(Method::PUT, &format!("/subscriptions/{id}"), details)
            .await
    }

    pub async fn delete_subscription(&self, id: SubscriptionId) -> Result<()> {
        self.call(Method::DELETE, &format!("/subscriptions/{id}"))
            .await
    }

    pub async fn link_subscription(
        &self,
        id: SubscriptionId,
        project: ProjectId,
        link: &LinkDetails,
    ) -> Result<()> {
        let path = format!("/subscriptions/{id}/projects/{project}");
        self.write(Method::PUT, &path, link).await
    }

    pub async fn unlink_subscription(&self, id: SubscriptionId, project: ProjectId) -> Result<()> {
        let path = format!("/subscriptions/{id}/projects/{project}");
        self.call(Method::DELETE, &path).await
    }

    pub async fn google(&self) -> Result<GoogleOverview> {
        self.get("/google").await
    }

    pub async fn start_google_login(&self, redirect_uri: String) -> Result<StartedLogin> {
        self.post("/google/login", &StartLogin { redirect_uri })
            .await
    }

    pub async fn finish_google_login(&self, login: &FinishLogin) -> Result<ConnectedAccount> {
        self.post("/google/accounts", login).await
    }

    pub async fn disconnect_google(&self, id: AccountId) -> Result<()> {
        self.call(Method::DELETE, &format!("/google/accounts/{id}"))
            .await
    }

    pub async fn google_calendars(&self, id: AccountId) -> Result<Vec<GoogleCalendar>> {
        self.get(&format!("/google/accounts/{id}/calendars")).await
    }

    pub async fn add_google_calendar(
        &self,
        id: AccountId,
        calendar: &AddCalendar,
    ) -> Result<AddedCalendar> {
        self.post(&format!("/google/accounts/{id}/calendars"), calendar)
            .await
    }
}

impl Api {
    pub async fn users(&self) -> Result<Vec<User>> {
        self.get("/users").await
    }

    pub async fn change_role(&self, id: UserId, role: &ChangeRole) -> Result<()> {
        self.write(Method::PATCH, &format!("/users/{id}"), role)
            .await
    }

    pub async fn remove_user(&self, id: UserId) -> Result<()> {
        self.call(Method::DELETE, &format!("/users/{id}")).await
    }

    pub async fn create_password_reset(&self, id: UserId) -> Result<CreatedReset> {
        read(self.request(Method::POST, &format!("/users/{id}/password-reset"))).await
    }

    pub async fn invites(&self) -> Result<Vec<Invite>> {
        self.get("/invites").await
    }

    pub async fn invite(&self, invite: &CreateInvite) -> Result<CreatedInvite> {
        self.post("/invites", invite).await
    }

    pub async fn revoke_invite(&self, id: InviteId) -> Result<()> {
        self.call(Method::DELETE, &format!("/invites/{id}")).await
    }

    pub async fn shared_projects(&self) -> Result<Vec<SharedProject>> {
        self.get("/admin/projects").await
    }

    pub async fn settings(&self) -> Result<Settings> {
        self.get("/admin/settings").await
    }

    pub async fn change_settings(&self, settings: &Settings) -> Result<()> {
        self.write(Method::PUT, "/admin/settings", settings).await
    }

    pub async fn google_client(&self) -> Result<ShownClient> {
        self.get("/admin/google").await
    }

    pub async fn set_google_client(&self, client: &GoogleClient) -> Result<()> {
        self.write(Method::PUT, "/admin/google", client).await
    }
}
