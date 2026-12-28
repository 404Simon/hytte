use hytte_client::Destination;
use rune::Tx;

use crate::google;
use crate::pages::Page;
use crate::state::State;

pub fn open(s: &mut State, link: &str, tx: &mut Tx) {
    if s.data.session.is_none() {
        return;
    }
    match link.parse() {
        Ok(Destination::Event(id)) => s.show_event(id),
        Ok(Destination::Google(login)) => {
            s.go_to(Page::Settings);
            google::finish_login(s, login, tx);
        }
        Err(_) => {}
    }
}
