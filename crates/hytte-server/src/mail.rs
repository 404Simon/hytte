use std::str::FromStr;
use std::time::Duration;

use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::{self, AsyncSmtpTransportBuilder};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::public_url::PublicUrl;
use crate::users::{Email, Name};

type Transport = AsyncSmtpTransport<Tokio1Executor>;

const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Deserialize, ToSchema)]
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

    pub async fn send_project_invite(
        &self,
        to: &Email,
        inviter: &Name,
        project: &Name,
        account_token: Option<&str>,
        language: Language,
    ) -> anyhow::Result<()> {
        let link = match account_token {
            Some(token) => self.public_url.invite(token),
            None => self.public_url.home(),
        };
        let (subject, intro) = match language {
            Language::De => (
                format!("{inviter} hat dich zu „{project}“ eingeladen"),
                format!(
                    "Hallo,\n\n{inviter} hat dich in Hytte zum Projekt „{project}“ eingeladen."
                ),
            ),
            Language::En => (
                format!("{inviter} invited you to \"{project}\""),
                format!("Hello,\n\n{inviter} invited you to the project \"{project}\" in Hytte."),
            ),
        };
        let instructions = match (language, account_token) {
            (Language::De, Some(_)) => {
                "Lege über diesen Link ein Konto an oder melde dich an. \
                 Danach kannst du die Einladung annehmen oder ablehnen. Der Link gilt sieben Tage."
            }
            (Language::De, None) => "Hier kannst du die Einladung annehmen oder ablehnen.",
            (Language::En, Some(_)) => {
                "Create an account or log in with this link. \
                 Then you can accept or decline the invite. The link expires after seven days."
            }
            (Language::En, None) => "You can accept or decline the invite here.",
        };
        let body = format!("{intro}\n\n{instructions}\n{link}\n");
        self.send(to, subject, body).await
    }

    pub async fn send_password_reset(
        &self,
        to: &Email,
        name: &Name,
        token: &str,
        language: Language,
    ) -> anyhow::Result<()> {
        let link = self.public_url.password_reset(token);
        let (subject, body) = match language {
            Language::De => (
                "Neues Passwort für Hytte",
                format!(
                    "Hallo {name},\n\n\
                     über diesen Link legst du ein neues Passwort fest:\n\
                     {link}\n\n\
                     Der Link gilt eine Stunde und funktioniert nur einmal. \
                     Wenn du kein neues Passwort angefordert hast, kannst du diese E-Mail ignorieren.\n"
                ),
            ),
            Language::En => (
                "Reset your Hytte password",
                format!(
                    "Hello {name},\n\n\
                     Choose a new password with this link:\n\
                     {link}\n\n\
                     The link works once and expires after one hour. \
                     If you didn't ask for a new password, you can ignore this email.\n"
                ),
            ),
        };
        self.send(to, subject.to_owned(), body).await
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
