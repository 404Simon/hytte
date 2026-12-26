use std::env::{self, VarError};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;

use anyhow::{Context, bail};
use tracing_subscriber::EnvFilter;

use crate::client_ip::TrustedProxies;
use crate::users::FirstAdmin;

pub struct Config {
    pub bind: SocketAddr,
    pub data_dir: PathBuf,
    pub log: EnvFilter,
    pub trusted_proxies: TrustedProxies,
    pub first_admin: Option<FirstAdmin>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            bind: parse("HYTTE_BIND")?.unwrap_or(([0, 0, 0, 0], 4800).into()),
            data_dir: parse("HYTTE_DATA_DIR")?.unwrap_or("/data".into()),
            log: parse("HYTTE_LOG")?.unwrap_or(EnvFilter::new("info")),
            trusted_proxies: match parse("HYTTE_TRUSTED_PROXIES")? {
                Some(proxies) => proxies,
                None => "172.16.0.0/12".parse()?,
            },
            first_admin: match (parse("HYTTE_ADMIN_EMAIL")?, parse("HYTTE_ADMIN_PASSWORD")?) {
                (Some(email), Some(password)) => Some(FirstAdmin { email, password }),
                (None, None) => None,
                _ => bail!("set both HYTTE_ADMIN_EMAIL and HYTTE_ADMIN_PASSWORD, or neither"),
            },
        })
    }
}

fn parse<T>(name: &str) -> anyhow::Result<Option<T>>
where
    T: FromStr<Err: std::error::Error + Send + Sync + 'static>,
{
    match env::var(name) {
        Err(VarError::NotPresent) => Ok(None),
        value => value
            .with_context(|| format!("read {name}"))?
            .parse()
            .map(Some)
            .with_context(|| format!("invalid {name}")),
    }
}
