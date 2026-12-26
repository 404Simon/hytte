use std::env::{self, VarError};
use std::net::SocketAddr;
use std::str::FromStr;

use anyhow::Context;
use tracing_subscriber::EnvFilter;

pub struct Config {
    pub bind: SocketAddr,
    pub log: EnvFilter,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            bind: parse("HYTTE_BIND", "0.0.0.0:4800")?,
            log: parse("HYTTE_LOG", "info")?,
        })
    }
}

fn parse<T>(name: &str, default: &str) -> anyhow::Result<T>
where
    T: FromStr<Err: std::error::Error + Send + Sync + 'static>,
{
    let value = match env::var(name) {
        Err(VarError::NotPresent) => default.to_owned(),
        value => value.with_context(|| format!("read {name}"))?,
    };
    value
        .parse()
        .with_context(|| format!("invalid {name}: {value}"))
}
