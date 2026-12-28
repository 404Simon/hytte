use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Redirect, Response};
use hytte_client::types::{CalendarDetails, Color, Email, LoginRequest, Name};
use hytte_client::{Client, Error, Headers, Result, ServerAddress, State};
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::time::{sleep, timeout};

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

const TOKEN: &str = "p-access-token";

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

    fn client(&self) -> Client {
        Client::open(&self.dir.path().join("copy.db")).unwrap()
    }

    async fn gateway(&self) -> Gateway {
        let server = self.server.address().to_owned();
        let token = Arc::new(Mutex::new("secret"));
        let wanted = Arc::clone(&token);
        let pass = async move |request: Request| {
            let sent = request.headers().get(TOKEN);
            if sent.is_some_and(|sent| sent == *wanted.lock().unwrap()) {
                forward(&server, request).await
            } else {
                (StatusCode::UNAUTHORIZED, "Unauthorized\n").into_response()
            }
        };
        let address = serve(Router::new().fallback(pass)).await;
        Gateway { address, token }
    }
}

struct Gateway {
    address: ServerAddress,
    token: Arc<Mutex<&'static str>>,
}

async fn serve(app: Router) -> ServerAddress {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(axum::serve(listener, app).into_future());
    address.parse().unwrap()
}

async fn forward(server: &str, request: Request) -> Response {
    let (mut parts, body) = request.into_parts();
    parts.uri = format!("{server}{}", parts.uri).parse::<Uri>().unwrap();
    let body = to_bytes(body, usize::MAX).await.unwrap();
    let request = http::Request::from_parts(parts, body).try_into().unwrap();
    let answer = reqwest::Client::new().execute(request).await.unwrap();
    http::Response::from(answer).map(Body::new)
}

fn headers(token: &str) -> Headers {
    let headers = HashMap::from([(TOKEN.to_owned(), token.to_owned())]);
    headers.try_into().unwrap()
}

async fn log_in(client: &Client, server: ServerAddress, token: &str) -> Result<()> {
    let request = LoginRequest {
        email: Email(EMAIL.to_owned()),
        password: PASSWORD.to_owned(),
    };
    client.log_in(server, headers(token), &request).await
}

#[tokio::test]
async fn the_headers_open_the_gateway_even_after_a_restart() {
    let desk = Desk::new();
    let gateway = desk.gateway().await.address;

    log_in(&desk.client(), gateway, "secret").await.unwrap();

    desk.client().sync().await.unwrap();
}

#[tokio::test]
async fn a_refusing_gateway_is_not_a_wrong_password() {
    let desk = Desk::new();
    let gateway = desk.gateway().await.address;

    let refused = log_in(&desk.client(), gateway, "wrong").await;

    assert!(matches!(refused, Err(Error::Gateway)), "{refused:?}");
}

#[tokio::test]
async fn a_refusing_gateway_keeps_the_session_until_the_logout() {
    let desk = Desk::new();
    let client = desk.client();
    let gateway = desk.gateway().await;
    log_in(&client, gateway.address, "secret").await.unwrap();
    *gateway.token.lock().unwrap() = "renewed";

    let refused = client.sync().await;

    assert!(matches!(refused, Err(Error::Gateway)), "{refused:?}");
    assert!(client.state().session.is_some());
    client.log_out().await.unwrap();
    assert!(client.state().session.is_none());
}

#[tokio::test]
async fn the_headers_stay_on_their_host() {
    let desk = Desk::new();
    let elsewhere = desk.gateway().await.address.to_string();
    let elsewhere = elsewhere.replace("127.0.0.1", "localhost");
    let redirect = async move |uri: Uri| Redirect::temporary(&format!("{elsewhere}{uri}"));
    let server = serve(Router::new().fallback(redirect)).await;

    let refused = log_in(&desk.client(), server, "secret").await;

    assert!(matches!(refused, Err(Error::Gateway)), "{refused:?}");
}

#[tokio::test]
async fn a_server_is_found_only_where_hytte_answers() {
    let desk = Desk::new();
    let client = desk.client();
    let gateway = desk.gateway().await.address;
    let website = serve(Router::new().fallback(async || "Welcome")).await;
    let nothing = "http://127.0.0.1:1".parse().unwrap();

    let found = client.find_server(gateway.clone(), headers("secret")).await;
    assert!(found.is_ok(), "{found:?}");
    let refused = client.find_server(gateway, headers("wrong")).await;
    assert!(matches!(refused, Err(Error::Gateway)), "{refused:?}");
    let other = client.find_server(website, headers("secret")).await;
    assert!(matches!(other, Err(Error::NoServer)), "{other:?}");
    let offline = client.find_server(nothing, headers("secret")).await;
    assert!(matches!(offline, Err(Error::Offline(_))), "{offline:?}");
}

#[tokio::test]
async fn live_changes_come_through_the_gateway() {
    let desk = Desk::new();
    let client = desk.client();
    let gateway = desk.gateway().await.address;
    log_in(&client, gateway.clone(), "secret").await.unwrap();
    let project = client.state().copy.projects[0].id();
    let mut state = client.subscribe();
    let change = async {
        sleep(Duration::from_secs(1)).await;
        let colleague = Arc::new(Client::open(&desk.dir.path().join("colleague.db")).unwrap());
        log_in(&colleague, gateway, "secret").await.unwrap();
        let details = CalendarDetails {
            name: Name("Garden".to_owned()),
            color: Color("#33b679".to_owned()),
        };
        colleague
            .api()
            .create_calendar(project, &details)
            .await
            .unwrap();
        let has_calendar = |state: &State| {
            let calendars = &state.copy.projects[0].calendars;
            calendars.iter().any(|calendar| calendar.name.0 == "Garden")
        };
        state.wait_for(has_calendar).await.unwrap();
    };

    tokio::select! {
        () = client.keep_synced() => panic!("the live sync ended"),
        changed = timeout(Duration::from_secs(10), change) => changed.unwrap(),
    }
}
