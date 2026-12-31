use std::str::FromStr;
use std::time::Duration;

use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::{self, AsyncSmtpTransportBuilder};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::language::{EmailText, Language};
use crate::monitoring;
use crate::public_url::PublicUrl;
use crate::users::{Email, Name};

type Transport = AsyncSmtpTransport<Tokio1Executor>;

const TIMEOUT: Duration = Duration::from_secs(10);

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
        self.send(
            to,
            &language.texts().email.invite,
            &[
                ("inviter", inviter.as_str()),
                ("link", &self.public_url.invite(token)),
            ],
        )
        .await
    }

    pub async fn send_project_invite(
        &self,
        to: &Email,
        inviter: &Name,
        project: &Name,
        account_token: Option<&str>,
        language: Language,
    ) -> anyhow::Result<()> {
        let texts = &language.texts().email;
        let (text, link) = match account_token {
            Some(token) => (
                &texts.project_invite_new_account,
                self.public_url.invite(token),
            ),
            None => (&texts.project_invite, self.public_url.home()),
        };
        self.send(
            to,
            text,
            &[
                ("inviter", inviter.as_str()),
                ("project", project.as_str()),
                ("link", &link),
            ],
        )
        .await
    }

    pub async fn send_password_reset(
        &self,
        to: &Email,
        name: &Name,
        token: &str,
        language: Language,
    ) -> anyhow::Result<()> {
        self.send(
            to,
            &language.texts().email.password_reset,
            &[
                ("name", name.as_str()),
                ("link", &self.public_url.password_reset(token)),
            ],
        )
        .await
    }

    async fn send(
        &self,
        to: &Email,
        text: &EmailText,
        values: &[(&str, &str)],
    ) -> anyhow::Result<()> {
        let message = Message::builder()
            .from(self.from.clone())
            .to(Mailbox::new(None, to.as_str().parse()?))
            .subject(fill(&text.subject, values))
            .header(ContentType::TEXT_PLAIN)
            .body(fill(&text.body, values))?;
        monitoring::request("email", self.transport.send(message)).await?;
        Ok(())
    }
}

fn fill(text: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(text.to_owned(), |text, (name, value)| {
        text.replace(&format!("{{{name}}}"), value)
    })
}
