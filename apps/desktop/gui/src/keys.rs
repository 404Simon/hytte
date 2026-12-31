use hytte_client::Panel;
use rune::{Key, KeyEvent, Tx};

use crate::editor::start_creating;
use crate::search;
use crate::state::{State, View};

pub fn capture(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if event.key == Key::Down && search::focus_first(s, tx) {
        return true;
    }
    if s.takes_shortcuts() && event.is_command('k') {
        search::open(s, tx);
        return true;
    }
    if tx.text_focused() || !s.takes_shortcuts() || event.mods != rune::Mods::default() {
        return false;
    }
    if matches!(&event.key, Key::Text(letter) if letter == "/") {
        search::open(s, tx);
        return true;
    }
    if matches!(&event.key, Key::Text(letter) if letter == "s") {
        s.toggle_panel(Panel::Sidebar);
        return true;
    }
    if !s.pages.is_empty() {
        let goes_back = event.key == Key::Escape;
        if goes_back {
            s.page_back();
        }
        return goes_back;
    }
    match &event.key {
        Key::Left => s.step(-1),
        Key::Right => s.step(1),
        Key::Escape if s.opened.is_some() => s.close_event(),
        Key::Text(letter) => match letter.as_str() {
            "n" => start_creating(s, s.day, None, tx),
            "t" => s.show(s.today()),
            "m" => s.switch_to(View::Month),
            "w" => s.switch_to(View::Week),
            "d" => s.toggle_panel(Panel::Agenda),
            "a" => s.switch_to(View::Agenda),
            _ => return false,
        },
        _ => return false,
    }
    true
}
