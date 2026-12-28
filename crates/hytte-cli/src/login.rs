use std::collections::HashMap;
use std::io::{BufRead, IsTerminal, Write, stderr, stdin};

use anyhow::Context;
use hytte_client::types::{Email, LoginRequest};
use hytte_client::{Headers, ServerAddress};
use hytte_desktop_core::Daemon;

pub async fn log_in(
    daemon: &Daemon,
    server: &str,
    headers: Vec<(String, String)>,
    email: Option<String>,
) -> anyhow::Result<()> {
    let server: ServerAddress = server.parse()?;
    let headers: Headers = headers.into_iter().collect::<HashMap<_, _>>().try_into()?;
    let email = email.map_or_else(|| ask("Email: "), Ok)?;
    let password = if stdin().is_terminal() {
        rpassword::prompt_password("Password: ")?
    } else {
        ask("Password: ")?
    };
    let request = LoginRequest {
        email: Email(email),
        password,
    };
    daemon.log_in(server, headers, request).await?;
    Ok(())
}

pub fn parse_header(typed: &str) -> anyhow::Result<(String, String)> {
    let (name, value) = typed
        .split_once(':')
        .context("a header looks like 'Name: value'")?;
    Ok((name.to_owned(), value.to_owned()))
}

fn ask(question: &str) -> std::io::Result<String> {
    write!(stderr(), "{question}")?;
    let mut answer = String::new();
    stdin().lock().read_line(&mut answer)?;
    Ok(answer.trim().to_owned())
}
