use std::str::FromStr;

use hytte_api::FinishLogin;
use url::Url;

use crate::occurrence::OccurrenceId;

pub const SCHEME: &str = "hytte";

#[derive(Clone, Debug)]
pub enum Destination {
    Event(OccurrenceId),
    Google(Option<FinishLogin>),
}

#[derive(Debug, thiserror::Error)]
#[error("this link leads nowhere")]
pub struct UnknownLink;

impl OccurrenceId {
    #[must_use]
    pub fn link(self) -> String {
        format!("{SCHEME}://event/{self}")
    }
}

impl FromStr for Destination {
    type Err = UnknownLink;

    fn from_str(link: &str) -> Result<Self, Self::Err> {
        let url = Url::parse(link).map_err(|_| UnknownLink)?;
        match (url.scheme(), url.host_str()) {
            (SCHEME, Some("event")) => {
                let id = url.path().trim_start_matches('/').parse();
                id.map(Self::Event).map_err(|_| UnknownLink)
            }
            (SCHEME, Some("connect-google")) => Ok(Self::Google(google_answer(&url))),
            _ => Err(UnknownLink),
        }
    }
}

fn google_answer(url: &Url) -> Option<FinishLogin> {
    let value = |wanted| {
        let mut values = url.query_pairs();
        let (_, value) = values.find(|(name, _)| name == wanted)?;
        Some(value.into_owned())
    };
    Some(FinishLogin {
        code: value("code")?,
        state: value("state")?,
    })
}

#[cfg(test)]
mod tests {
    use hytte_api::EventId;
    use jiff::civil::date;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn the_link_of_an_event_leads_to_it() {
        let id = OccurrenceId {
            event: EventId(Uuid::from_u128(7)),
            date: date(2026, 3, 1),
        };
        let destination = id.link().parse();
        assert!(matches!(destination, Ok(Destination::Event(found)) if found == id));
    }

    #[test]
    fn a_google_answer_keeps_its_code() {
        let answer = "hytte://connect-google?state=app.secret&code=4%2F0A".parse();
        let Ok(Destination::Google(Some(login))) = answer else {
            panic!("{answer:?}");
        };
        assert_eq!((&*login.state, &*login.code), ("app.secret", "4/0A"));
    }

    #[test]
    fn a_refused_login_has_no_code() {
        let answer = "hytte://connect-google?error=access_denied&state=app.secret".parse();
        assert!(matches!(answer, Ok(Destination::Google(None))));
    }

    #[test]
    fn foreign_links_lead_nowhere() {
        for link in [
            "https://example.org/event/1",
            "hytte://settings",
            "hytte://event/1",
        ] {
            assert!(link.parse::<Destination>().is_err());
        }
    }
}
