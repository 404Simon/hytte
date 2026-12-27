use hytte_core::SearchIndex;

const TEXTS: [&str; 4] = [
    "Team meeting\nBerlin\nWork",
    "Café with Zoë\nHauptstraße 5\nPersonal",
    "Müllabfuhr\n\nHome",
    "Steam bath\nhttps://example.org/spa",
];

const NOTHING: [usize; 0] = [];

fn find(query: &str) -> Vec<usize> {
    SearchIndex::new(TEXTS.map(str::to_owned)).find(query)
}

#[test]
fn every_word_has_to_start_a_word_of_the_text() {
    assert_eq!(find("team"), [0]);
    assert_eq!(find("ber tea"), [0]);
    assert_eq!(find("team paris"), NOTHING);
    assert_eq!(find("eting"), NOTHING);
}

#[test]
fn case_accents_and_special_letters_do_not_matter() {
    assert_eq!(find("CAFE zoe"), [1]);
    assert_eq!(find("café"), [1]);
    assert_eq!(find("hauptstrasse"), [1]);
    assert_eq!(find("Hauptstraße"), [1]);
    assert_eq!(find("mull"), [2]);
    assert_eq!(find("Mu\u{308}ll"), [2]);
}

#[test]
fn punctuation_separates_words() {
    assert_eq!(find("example.org"), [3]);
    assert_eq!(find("spa"), [3]);
    assert_eq!(find("meeting, berlin!"), [0]);
}

#[test]
fn an_empty_query_finds_everything() {
    assert_eq!(find(" "), [0, 1, 2, 3]);
}
