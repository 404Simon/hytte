use std::collections::HashMap;

use hytte_client::own_zone;
use hytte_client::types::{
    Access, Address, CalendarDetails, Color, CreateSubscription, Language, LinkDetails, ProjectId,
    Source, Subscription, SubscriptionDetails, SubscriptionId,
};
use hytte_texts::{Phrases, fill};
use jiff::Timestamp;

use crate::failure::{Failure, Result};
use crate::hytte::Hytte;

#[derive(uniffi::Record)]
pub struct SubscriptionView {
    pub id: SubscriptionId,
    pub name: String,
    pub color: Color,
    pub status: String,
    pub is_editable: bool,
    pub links: HashMap<ProjectId, Access>,
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn subscriptions(&self, language: Language) -> Result<Vec<SubscriptionView>> {
        let subscriptions = self.client.api().subscriptions().await;
        let subscriptions = subscriptions.map_err(Failure::new)?.into_iter();
        let phrases = Phrases::new(language);
        Ok(subscriptions
            .map(|subscription| subscription_view(subscription, phrases))
            .collect())
    }

    pub async fn subscribe(&self, address: String, details: CalendarDetails) -> Result<()> {
        let subscription = CreateSubscription {
            address: Address(address),
            color: details.color,
            name: details.name,
            zone: own_zone(),
        };
        let subscribed = self.client.api().subscribe(&subscription).await;
        subscribed.map_err(Failure::new)
    }

    pub async fn change_subscription(
        &self,
        id: SubscriptionId,
        details: CalendarDetails,
    ) -> Result<()> {
        let CalendarDetails { color, name } = details;
        let details = SubscriptionDetails { color, name };
        let changed = self.client.api().change_subscription(id, &details).await;
        changed.map_err(Failure::new)
    }

    pub async fn delete_subscription(&self, id: SubscriptionId) -> Result<()> {
        let deleted = self.client.api().delete_subscription(id).await;
        deleted.map_err(Failure::new)
    }

    pub async fn show_subscription(
        &self,
        id: SubscriptionId,
        project: ProjectId,
        access: Option<Access>,
    ) -> Result<()> {
        let api = self.client.api();
        let changed = match access {
            Some(access) => {
                let link = LinkDetails { access };
                api.link_subscription(id, project, &link).await
            }
            None => api.unlink_subscription(id, project).await,
        };
        changed.map_err(Failure::new)
    }
}

fn subscription_view(subscription: Subscription, phrases: Phrases) -> SubscriptionView {
    let texts = &phrases.texts.subscriptions;
    let loaded = Timestamp::from_second(subscription.loaded_at).unwrap_or_default();
    let loaded = own_zone().local(loaded);
    let day = phrases.dates.short_day(loaded.date());
    let time = phrases.dates.time(loaded);
    let status = if subscription.failed {
        texts.failed
    } else {
        texts.loaded
    };
    let links = subscription.links.into_iter();
    SubscriptionView {
        id: subscription.id,
        name: subscription.name.0,
        color: subscription.color,
        status: fill(status, &[("day", &day), ("time", &time)]),
        is_editable: matches!(subscription.source, Source::Google { editable: true, .. }),
        links: links.map(|link| (link.project_id, link.access)).collect(),
    }
}
