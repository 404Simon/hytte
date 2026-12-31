use std::env::{self, VarError};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;

use anyhow::{Context, bail};
use tracing_subscriber::EnvFilter;

use crate::mail::MailSettings;
use crate::networks::Networks;
use crate::subscriptions::Endpoints;
use crate::users::FirstAdmin;

pub struct Config {
    pub bind: SocketAddr,
    pub metrics_bind: Option<SocketAddr>,
    pub data_dir: PathBuf,
    pub web_dir: PathBuf,
    pub log: EnvFilter,
    pub trusted_proxies: Networks,
    pub calendar_networks: Networks,
    pub google: Endpoints,
    pub first_admin: Option<FirstAdmin>,
    pub mail: Option<MailSettings>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            bind: parse("HYTTE_BIND")?.unwrap_or_else(|| ([0, 0, 0, 0], 4800).into()),
            metrics_bind: parse("HYTTE_METRICS_BIND")?,
            data_dir: parse("HYTTE_DATA_DIR")?.unwrap_or_else(|| "/data".into()),
            web_dir: parse("HYTTE_WEB_DIR")?.unwrap_or_else(|| "/usr/share/hytte".into()),
            log: parse("HYTTE_LOG")?.unwrap_or_else(|| EnvFilter::new("info")),
            trusted_proxies: match parse("HYTTE_TRUSTED_PROXIES")? {
                Some(proxies) => proxies,
                None => "172.16.0.0/12".parse()?,
            },
            calendar_networks: parse("HYTTE_CALENDAR_NETWORKS")?.unwrap_or_default(),
            google: parse("HYTTE_GOOGLE_URL")?.unwrap_or_default(),
            first_admin: match (parse("HYTTE_ADMIN_EMAIL")?, parse("HYTTE_ADMIN_PASSWORD")?) {
                (Some(email), Some(password)) => Some(FirstAdmin { email, password }),
                (None, None) => None,
                _ => bail!("set both HYTTE_ADMIN_EMAIL and HYTTE_ADMIN_PASSWORD, or neither"),
            },
            mail: match (
                parse("HYTTE_SMTP_URL")?,
                parse("HYTTE_MAIL_FROM")?,
                parse("HYTTE_PUBLIC_URL")?,
            ) {
                (Some(server), Some(from), Some(public_url)) => Some(MailSettings {
                    server,
                    from,
                    public_url,
                }),
                (None, None, _) => None,
                _ => bail!("email needs HYTTE_SMTP_URL, HYTTE_MAIL_FROM and HYTTE_PUBLIC_URL"),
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
