use hytte_client::types::FinishLogin;
use rune::Tx;
use url::Url;

use crate::google;
use crate::pages::Page;
use crate::state::State;

pub const SCHEME: &str = "hytte";

#[derive(Debug)]
enum Destination {
    Google(Option<FinishLogin>),
}

pub fn open(s: &mut State, link: &str, tx: &mut Tx) {
    if s.data.session.is_none() {
        return;
    }
    match parse(link) {
        Some(Destination::Google(login)) => {
            s.go_to(Page::Settings);
            google::finish_login(s, login, tx);
        }
        None => {}
    }
}

fn parse(link: &str) -> Option<Destination> {
    let url = Url::parse(link).ok().filter(|url| url.scheme() == SCHEME)?;
    match url.host_str()? {
        "connect-google" => {
            let value = |wanted| {
                let mut values = url.query_pairs();
                let (_, value) = values.find(|(name, _)| name == wanted)?;
                Some(value.into_owned())
            };
            let login = value("state").zip(value("code"));
            let login = login.map(|(state, code)| FinishLogin { code, state });
            Some(Destination::Google(login))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_google_answer_keeps_its_code() {
        let answer = parse("hytte://connect-google?state=app.secret&code=4%2F0A");
        let Some(Destination::Google(Some(login))) = answer else {
            panic!("{answer:?}");
        };
        assert_eq!((&*login.state, &*login.code), ("app.secret", "4/0A"));
    }

    #[test]
    fn a_refused_login_has_no_code() {
        let answer = parse("hytte://connect-google?error=access_denied&state=app.secret");
        assert!(matches!(answer, Some(Destination::Google(None))));
    }

    #[test]
    fn foreign_links_lead_nowhere() {
        assert!(parse("https://example.org/event/1").is_none());
        assert!(parse("hytte://settings").is_none());
    }
}
