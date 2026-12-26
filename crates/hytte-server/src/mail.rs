use std::str::FromStr;
use std::time::Duration;

use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::{self, AsyncSmtpTransportBuilder};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde::Deserialize;

use crate::public_url::PublicUrl;
use crate::users::{Email, Name};

type Transport = AsyncSmtpTransport<Tokio1Executor>;

const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    De,
    En,
}

pub struct SmtpServer(AsyncSmtpTransportBuilder);

impl FromStr for SmtpServer {
    type Err = smtp::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Transport::from_url(value).map(Self)
    }
}

pub struct MailSettings {
    pub server: SmtpServer,
    pub from: Mailbox,
    pub public_url: PublicUrl,
}

pub struct Mailer {
    transport: Transport,
    from: Mailbox,
    public_url: PublicUrl,
}

impl Mailer {
    pub fn new(settings: MailSettings) -> Self {
        Self {
            transport: settings.server.0.timeout(Some(TIMEOUT)).build(),
            from: settings.from,
            public_url: settings.public_url,
        }
    }

    pub async fn send_invite(
        &self,
        to: &Email,
        inviter: &Name,
        token: &str,
        language: Language,
    ) -> anyhow::Result<()> {
        let link = self.public_url.invite(token);
        let (subject, body) = match language {
            Language::De => (
                format!("{inviter} hat dich zu Hytte eingeladen"),
                format!(
                    "Hallo,\n\n\
                     {inviter} hat dich zu Hytte eingeladen, einer App für gemeinsame Kalender und Aufgaben.\n\n\
                     Über diesen Link legst du dein Konto an:\n\
                     {link}\n\n\
                     Der Link gilt sieben Tage und funktioniert nur einmal.\n"
                ),
            ),
            Language::En => (
                format!("{inviter} invited you to Hytte"),
                format!(
                    "Hello,\n\n\
                     {inviter} invited you to Hytte, an app for shared calendars and tasks.\n\n\
                     Create your account with this link:\n\
                     {link}\n\n\
                     The link works once and expires after seven days.\n"
                ),
            ),
        };
        self.send(to, subject, body).await
    }

    async fn send(&self, to: &Email, subject: String, body: String) -> anyhow::Result<()> {
        let message = Message::builder()
            .from(self.from.clone())
            .to(Mailbox::new(None, to.as_str().parse()?))
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body)?;
        self.transport.send(message).await?;
        Ok(())
    }
}
