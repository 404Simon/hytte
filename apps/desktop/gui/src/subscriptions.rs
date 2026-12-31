use hytte_client::types::{
    Access, Address, CreateSubscription, LinkDetails, Name, ProjectId, Source, Subscription,
    SubscriptionDetails, SubscriptionId,
};
use hytte_texts::{Texts, fill};
use jiff::Timestamp;
use rune::{El, Tx, col, row, text};

use crate::action::Area;
use crate::color_field::{ChosenColor, color_field};
use crate::confirm::Confirm;
use crate::form::{self, Form, Input, Kind};
use crate::pages::soft;
use crate::popup::{Choice, Popup};
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme::{self, Palette, Tones, poster};
use crate::widgets::{DIALOG_WIDTH, Look, button, dialog, enabled, pressable, select};

const PAYLOAD_TOO_LARGE: u16 = 413;
const UNPROCESSABLE: u16 = 422;
const BAD_GATEWAY: u16 = 502;

pub struct NewSubscription {
    color: ChosenColor,
    pub form: Form,
}

pub struct OpenSubscription {
    id: SubscriptionId,
    color: ChosenColor,
    pub form: Form,
}

pub fn subscribe(s: &mut State, tx: &mut Tx) {
    s.dialog = Some(Dialog::NewSubscription(NewSubscription {
        color: ChosenColor::new(None),
        form: Form::new(["", ""]),
    }));
    tx.focus_when_shown(form::key(Area::Dialog, 0), false);
}

pub fn list(s: &State, p: &Palette, subscriptions: &[Subscription]) -> El {
    let rows = subscriptions
        .iter()
        .map(|subscription| subscription_row(s, p, subscription));
    col()
        .w_full()
        .gap(8.0)
        .child(soft(p, s.phrases.texts.subscriptions.text).pb(8.0))
        .children(rows)
}

fn subscription_row(s: &State, p: &Palette, subscription: &Subscription) -> El {
    let texts = &s.phrases.texts.subscriptions;
    let Subscription {
        id,
        name,
        color,
        failed,
        loaded_at,
        ..
    } = subscription;
    let loaded = s
        .zone
        .local(Timestamp::from_second(*loaded_at).unwrap_or_default());
    let status = if *failed { texts.failed } else { texts.loaded };
    let day = s.phrases.dates.short_day(loaded.date());
    let time = s.phrases.dates.time(loaded);
    let status = fill(status, &[("day", &day), ("time", &time)]);
    let tones = Tones::of(p, color);
    let (id, name, color) = (*id, name.clone(), color.clone());
    pressable(
        col().key(format!("subscription-{id}")),
        "button",
        name.as_str(),
    )
    .w_full()
    .px(16.0)
    .py(12.0)
    .radius(17.0)
    .fill(tones.slab)
    .press_scale(0.98)
    .child(
        text(name.as_str())
            .font(poster(30.0))
            .color(tones.ink)
            .wrap(),
    )
    .child(
        text(status)
            .font(theme::SMALL_STRONG)
            .color(tones.soft)
            .wrap(),
    )
    .on_press(move |s: &mut State| {
        s.dialog = Some(Dialog::Subscription(OpenSubscription {
            id,
            color: ChosenColor::new(Some(&color)),
            form: Form::new([name.as_str()]),
        }));
    })
}

pub fn new_view(scene: &Scene, open: &NewSubscription, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = s.phrases.texts;
    let color = color_field(s, p, &open.color, |s| match &mut s.dialog {
        Some(Dialog::NewSubscription(open)) => Some(&mut open.color),
        _ => None,
    });
    let content = form::view(
        p,
        &open.form,
        Area::Dialog,
        &[
            Input::new(texts.subscriptions.address, Kind::Text)
                .hint(texts.subscriptions.address_hint),
            Input::new(texts.calendars.name, Kind::Text),
        ],
        Some(color),
        texts.subscriptions.subscribe,
        create,
    );
    let size = (DIALOG_WIDTH, height);
    let title = texts.subscriptions.create;
    dialog(p, title, size, |s| s.dialog = None, content)
}

fn create(s: &mut State, _: &mut Tx) {
    let Some(Dialog::NewSubscription(open)) = &s.dialog else {
        return;
    };
    let Some([address, name]) = open.form.values() else {
        return;
    };
    let subscription = CreateSubscription {
        address: Address(address.trim().to_owned()),
        color: open.color.color.clone(),
        name: Name(name.clone()),
        zone: s.zone.clone(),
    };
    let texts = &s.phrases.texts.subscriptions;
    s.perform(
        Area::Dialog,
        &[
            (PAYLOAD_TOO_LARGE, texts.too_large),
            (UNPROCESSABLE, texts.not_a_calendar),
            (BAD_GATEWAY, texts.unreachable),
        ],
        async move |daemon| daemon.api().subscribe(&subscription).await,
        move |s, (), tx| {
            let created = s.phrases.texts.subscriptions.created;
            s.toast(fill(created, &[("calendar", &name)]), tx);
        },
    );
}

pub fn view(scene: &Scene, open: &OpenSubscription, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = s.phrases.texts;
    let id = open.id;
    let subscriptions = s
        .pages
        .last()
        .map_or(&[][..], |page| &page.remote.subscriptions);
    let subscription = subscriptions
        .iter()
        .find(|subscription| subscription.id == id);
    let color = color_field(s, p, &open.color, |s| match &mut s.dialog {
        Some(Dialog::Subscription(open)) => Some(&mut open.color),
        _ => None,
    });
    let form = form::view(
        p,
        &open.form,
        Area::Dialog,
        &[Input::new(texts.calendars.name, Kind::Text)],
        Some(color),
        texts.common.save,
        save,
    );
    let title = subscription.map_or("", |subscription| &subscription.name);
    let name = title.to_owned();
    let delete = button(
        p,
        "delete-subscription",
        texts.subscriptions.delete,
        Look::Danger,
    )
    .w_full()
    .on_press(move |s: &mut State| ask_to_delete(s, id, &name));
    let content = col()
        .w_full()
        .gap(24.0)
        .children(subscription.map(|subscription| projects(s, p, subscription)))
        .child(form)
        .child(delete.mt(-12.0));
    let size = (DIALOG_WIDTH, height);
    dialog(p, title, size, |s| s.dialog = None, content)
}

fn save(s: &mut State, _: &mut Tx) {
    let Some(Dialog::Subscription(open)) = &s.dialog else {
        return;
    };
    let Some([name]) = open.form.values() else {
        return;
    };
    let id = open.id;
    let details = SubscriptionDetails {
        color: open.color.color.clone(),
        name: Name(name),
    };
    s.perform(
        Area::Dialog,
        &[],
        async move |daemon| daemon.api().change_subscription(id, &details).await,
        |_, (), _| {},
    );
}

fn ask_to_delete(s: &mut State, id: SubscriptionId, name: &str) {
    let texts = &s.phrases.texts.subscriptions;
    let title = fill(texts.delete_title, &[("calendar", name)]);
    let run = move |s: &mut State| {
        s.perform(
            Area::Dialog,
            &[],
            async move |daemon| daemon.api().delete_subscription(id).await,
            |_, (), _| {},
        );
    };
    s.dialog = Some(Confirm::open(title, texts.delete_text, texts.delete, run));
}

const fn access_name(texts: &Texts, access: Option<Access>) -> &'static str {
    let names = &texts.subscriptions.access;
    match access {
        None => names.none,
        Some(Access::Busy) => names.busy,
        Some(Access::Details) => names.details,
        Some(Access::Edit) => names.edit,
    }
}

fn projects(s: &State, p: &Palette, subscription: &Subscription) -> El {
    let texts = &s.phrases.texts.subscriptions;
    let access_to = |id| {
        let mut links = subscription.links.iter();
        links
            .find(|link| link.project_id == id)
            .map(|link| link.access)
    };
    let is_editable = matches!(subscription.source, Source::Google { editable: true, .. });
    let projects = s.data.copy.sorted_projects();
    let rows = projects
        .iter()
        .filter(|project| project.is_managed() || access_to(project.id()).is_some())
        .map(|project| {
            let id = project.id();
            let name = s.phrases.project_name(project);
            let access = access_select(s, p, subscription.id, id, access_to(id), is_editable, name);
            row()
                .key(format!("shown-in-{id}"))
                .w_full()
                .gap(16.0)
                .items_center()
                .child(
                    text(name)
                        .font(theme::BODY_STRONG)
                        .color(p.ink)
                        .truncate()
                        .grow(1.0)
                        .w(0.0),
                )
                .child(access)
        });
    col()
        .role("group")
        .label(texts.projects)
        .w_full()
        .gap(16.0)
        .child(soft(p, texts.access_hint))
        .children(rows)
}

fn access_select(
    s: &State,
    p: &Palette,
    subscription: SubscriptionId,
    project: ProjectId,
    chosen: Option<Access>,
    is_editable: bool,
    label: &str,
) -> El {
    let key = format!("access-{project}");
    let shown = access_name(s.phrases.texts, chosen);
    let is_free = !s.is_running(&key);
    enabled(
        select(p, &key, &format!("{label}: {shown}"), shown),
        is_free,
    )
    .on_press(move |s: &mut State| {
        let edit = is_editable.then_some(Some(Access::Edit));
        let choices = [None, Some(Access::Busy), Some(Access::Details)]
            .into_iter()
            .chain(edit)
            .map(|access| {
                let key = key.clone();
                let label = access_name(s.phrases.texts, access);
                Choice::new(label, access == chosen, move |s| {
                    s.run_once(&key, &[], async move |daemon| match access {
                        None => {
                            daemon
                                .api()
                                .unlink_subscription(subscription, project)
                                .await
                        }
                        Some(access) => {
                            let link = LinkDetails { access };
                            let api = daemon.api();
                            api.link_subscription(subscription, project, &link).await
                        }
                    });
                })
            });
        s.popup = Some(Popup::choices(key.as_str(), choices.collect()));
    })
}
