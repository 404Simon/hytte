use hytte_client::State;
use hytte_client::types::Language;

#[must_use]
pub fn language_of(state: &State) -> Language {
    state.language().unwrap_or_else(system_language)
}

fn system_language() -> Language {
    sys_locale::get_locales()
        .find_map(|locale| match locale.split(['-', '_']).next()? {
            "de" => Some(Language::De),
            "en" => Some(Language::En),
            _ => None,
        })
        .unwrap_or(Language::En)
}
