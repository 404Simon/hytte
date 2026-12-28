use std::sync::Arc;
use std::time::Duration;

use hytte_client::core::{Range, Zone};
use hytte_client::types::{
    Answer, CalendarDetails, Color, Email, LoginRequest, Name, ProjectDetails, Sidebar,
};
use hytte_client::{
    Client, Deleted, Draft, Error, Headers, Occurrence, Scope, ServerAddress, State,
};
use hytte_desktop_core::{Daemon, Place, Socket};
use jiff::civil::date;
use tempfile::TempDir;
use tokio::time::timeout;

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

struct Desk {
    server: Server,
    dir: TempDir,
}

impl Desk {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::start(&mut command_with_admin(dir.path()));
        Self { server, dir }
    }

    fn client(&self, name: &str) -> Arc<Client> {
        Arc::new(Client::open(&self.dir.path().join(name)).unwrap())
    }

    fn address(&self) -> ServerAddress {
        self.server.address().parse().unwrap()
    }

    async fn logged_in(&self, name: &str) -> Arc<Client> {
        let client = self.client(name);
        log_in(&client, self.address(), PASSWORD).await.unwrap();
        let project = Arc::clone(&client.state().copy.projects[0]);
        if project.calendars.is_empty() {
            let details = CalendarDetails {
                name: Name("Personal".to_owned()),
                color: Color("#33b679".to_owned()),
            };
            let api = client.api();
            let created = api.create_calendar(project.id(), &details).await;
            created.unwrap();
        }
        client
    }
}

async fn log_in(
    client: &Client,
    server: ServerAddress,
    password: &str,
) -> hytte_client::Result<()> {
    let request = LoginRequest {
        email: Email(EMAIL.to_owned()),
        password: password.to_owned(),
    };
    client.log_in(server, Headers::default(), &request).await
}

fn zone() -> Zone {
    "Europe/Berlin".parse().unwrap()
}

fn draft(client: &Client, title: &str) -> Draft {
    let copy = client.state().copy;
    let calendar = copy.projects[0].calendars[0].id;
    Draft {
        title: title.to_owned(),
        ..Draft::new(date(2026, 3, 2).at(10, 0, 0, 0), false, calendar)
    }
}

fn weekly(client: &Client) -> Draft {
    Draft {
        repeat: Some(
            serde_json::from_str(r#"{"rule":"FREQ=WEEKLY","end":{"kind":"never"}}"#).unwrap(),
        ),
        ..draft(client, "Rehearsal")
    }
}

fn march(state: &State) -> Vec<Occurrence> {
    let range = Range::new(date(2026, 3, 1), date(2026, 4, 1), zone()).unwrap();
    state.copy.occurrences(&state.preferences, &range, &zone())
}

fn starts(client: &Client) -> Vec<String> {
    march(&client.state())
        .iter()
        .map(|occurrence| {
            let start = occurrence.seen.start.strftime("%d %H:%M");
            format!("{start} {}", occurrence.wording.title)
        })
        .collect()
}

async fn eventually(client: &Client, wanted: impl Fn(&State) -> bool) {
    let mut state = client.subscribe();
    timeout(
        Duration::from_secs(10),
        state.wait_for(|state| wanted(state)),
    )
    .await
    .expect("the state changes in time")
    .unwrap();
}

#[tokio::test]
async fn a_wrong_password_starts_no_session() {
    let desk = Desk::new();
    let client = desk.client("copy.db");

    let refused = log_in(&client, desk.address(), "wrong password").await;

    assert_eq!(refused.unwrap_err().status().unwrap(), 401);
    assert!(client.state().session.is_none());
}

#[tokio::test]
async fn the_copy_is_there_after_a_restart_without_the_server() {
    let desk = Desk::new();
    let client = desk.logged_in("copy.db").await;
    client
        .api()
        .create(&draft(&client, "Coffee"), &zone())
        .await
        .unwrap();
    drop(client);
    let Desk { server, dir } = desk;
    drop(server);

    let client = Client::open(&dir.path().join("copy.db")).unwrap();

    assert_eq!(client.state().user().unwrap().email.as_str(), EMAIL);
    assert_eq!(starts(&client), ["02 10:00 Coffee"]);
    assert!(matches!(client.sync().await, Err(Error::Offline(_))));
    assert!(!client.state().online);
    assert_eq!(starts(&client), ["02 10:00 Coffee"]);
}

#[tokio::test]
async fn a_change_on_one_device_arrives_on_another() {
    let desk = Desk::new();
    let phone = desk.logged_in("phone.db").await;
    let computer = Arc::new(desk.logged_in("computer.db").await);
    let syncing = Arc::clone(&computer);
    let live = tokio::spawn(async move { syncing.keep_synced().await });

    phone
        .api()
        .create(&draft(&phone, "Coffee"), &zone())
        .await
        .unwrap();
    eventually(&computer, |state| march(state).len() == 1).await;

    let occurrence = march(&phone.state()).remove(0);
    phone
        .api()
        .delete(occurrence.id(), Scope::All)
        .await
        .unwrap();
    eventually(&computer, |state| march(state).is_empty()).await;

    live.abort();
}

#[tokio::test]
async fn one_date_of_a_series_moves_alone() {
    let desk = Desk::new();
    let client = desk.logged_in("copy.db").await;
    client
        .api()
        .create(&weekly(&client), &zone())
        .await
        .unwrap();
    let second = march(&client.state()).remove(1);
    let mut after = Draft::of(&second);
    after.move_to(date(2026, 3, 10).at(18, 30, 0, 0));

    let changed = client
        .api()
        .change(&second, &after, Scope::This, &zone())
        .await
        .unwrap();

    assert_eq!(changed, second.id());
    assert_eq!(
        starts(&client),
        [
            "02 10:00 Rehearsal",
            "10 18:30 Rehearsal",
            "16 10:00 Rehearsal",
            "23 10:00 Rehearsal",
            "30 10:00 Rehearsal",
        ]
    );
}

#[tokio::test]
async fn later_dates_of_a_series_change_together() {
    let desk = Desk::new();
    let client = desk.logged_in("copy.db").await;
    client
        .api()
        .create(&weekly(&client), &zone())
        .await
        .unwrap();
    let third = march(&client.state()).remove(2);
    let mut after = Draft::of(&third);
    after.title = "Concert".to_owned();
    after.move_to(date(2026, 3, 17).at(20, 0, 0, 0));

    let changed = client
        .api()
        .change(&third, &after, Scope::Following, &zone())
        .await
        .unwrap();

    assert_eq!(changed.date, date(2026, 3, 17));
    assert_eq!(
        starts(&client),
        [
            "02 10:00 Rehearsal",
            "09 10:00 Rehearsal",
            "17 20:00 Concert",
            "24 20:00 Concert",
            "31 20:00 Concert",
        ]
    );
}

#[tokio::test]
async fn a_whole_series_gets_a_new_rule_and_a_new_day() {
    let desk = Desk::new();
    let client = desk.logged_in("copy.db").await;
    let mut before = weekly(&client);
    before.repeat = Some(
        serde_json::from_str(r#"{"rule":"FREQ=WEEKLY;BYDAY=MO","end":{"kind":"never"}}"#).unwrap(),
    );
    client.api().create(&before, &zone()).await.unwrap();
    let first = march(&client.state()).remove(0);
    let mut after = Draft::of(&first);
    after.move_to(date(2026, 3, 3).at(10, 0, 0, 0));
    after.repeat = Some(
        serde_json::from_str(
            r#"{"rule":"FREQ=WEEKLY;INTERVAL=2","end":{"kind":"count","count":2}}"#,
        )
        .unwrap(),
    );

    client
        .api()
        .change(&first, &after, Scope::All, &zone())
        .await
        .unwrap();

    assert_eq!(
        starts(&client),
        ["03 10:00 Rehearsal", "17 10:00 Rehearsal"]
    );
}

#[tokio::test]
async fn deleted_dates_come_back() {
    let desk = Desk::new();
    let client = desk.logged_in("copy.db").await;
    client
        .api()
        .create(&weekly(&client), &zone())
        .await
        .unwrap();
    let before = starts(&client);
    let second = march(&client.state()).remove(1);

    for (scope, left) in [(Scope::This, 4), (Scope::All, 0), (Scope::Following, 1)] {
        let deleted: Deleted = client.api().delete(second.id(), scope).await.unwrap();
        assert_eq!(starts(&client).len(), left, "{scope:?}");
        client.api().restore(deleted).await.unwrap();
        assert_eq!(starts(&client), before, "{scope:?}");
    }
}

#[tokio::test]
async fn an_answer_for_one_date_does_not_count_for_the_others() {
    let desk = Desk::new();
    let client = desk.logged_in("copy.db").await;
    client
        .api()
        .create(&weekly(&client), &zone())
        .await
        .unwrap();
    let user = client.state().user().unwrap().id;
    let second = march(&client.state()).remove(1);

    client
        .api()
        .answer(second.id().event, second.answered_date(), Answer::No)
        .await
        .unwrap();

    let answers: Vec<_> = march(&client.state())
        .iter()
        .map(|occurrence| occurrence.answer_of(user))
        .collect();
    assert_eq!(answers, [None, Some(Answer::No), None, None, None]);
}

#[tokio::test]
async fn an_ended_session_clears_the_copy() {
    let desk = Desk::new();
    let client = desk.logged_in("copy.db").await;

    client.api().log_out().await.unwrap();

    assert!(client.state().session.is_none());
    assert!(client.state().copy.projects.is_empty());
    drop(client);
    assert!(desk.client("copy.db").state().session.is_none());
}

#[tokio::test]
async fn a_failed_arrangement_of_the_sidebar_is_taken_back() {
    let desk = Desk::new();
    let client = desk.logged_in("copy.db").await;
    let project = client.state().copy.projects[0].id();
    let shown = client.state().copy.sidebar.clone();
    let hidden = Sidebar {
        hidden_projects: vec![project],
        ..shown.clone()
    };
    client.arrange_sidebar(hidden).await.unwrap();
    assert!(client.state().copy.listed_projects().is_empty());

    drop(desk.server);
    let failed = client.arrange_sidebar(shown).await;

    assert!(matches!(failed, Err(Error::Offline(_))));
    assert!(client.state().copy.listed_projects().is_empty());
}

#[tokio::test]
async fn programs_share_what_the_daemon_knows() {
    let desk = Desk::new();
    let place = Place::new(desk.dir.path().join("programs"));
    place.create().unwrap();
    let client = desk.logged_in("programs/hytte.db").await;
    tokio::spawn(Socket::bind(&place).unwrap().serve(client));
    let window = Daemon::connect_or_start(&place).await.unwrap();
    let command = Daemon::connect_or_start(&place).await.unwrap();
    let calendar = window.state().copy.projects[0].calendars[0].id;
    let coffee = Draft {
        title: "Coffee".to_owned(),
        ..Draft::new(date(2026, 3, 2).at(10, 0, 0, 0), false, calendar)
    };

    let id = command.api().create(&coffee, &zone()).await.unwrap();
    assert!(command.state().copy.source(id).is_some());
    let mut seen = window.subscribe();
    let arrival = seen.wait_for(|state| state.copy.source(id).is_some());
    timeout(Duration::from_secs(10), arrival)
        .await
        .expect("the change arrives in time")
        .unwrap();

    let project = window.state().copy.projects[0].id();
    let nameless = ProjectDetails {
        name: Name(String::new()),
    };
    let refused = window.api().rename_project(project, &nameless).await;
    assert!(matches!(refused, Err(Error::Refused { .. })));

    window.log_out().await.unwrap();
    let mut left = command.subscribe();
    let farewell = left.wait_for(|state| state.session.is_none());
    timeout(Duration::from_secs(10), farewell)
        .await
        .expect("the logout arrives in time")
        .unwrap();
}
