use hytte_client::types::Language;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/texts.rs"));
}

pub use generated::*;

#[must_use]
pub const fn texts_in(language: Language) -> &'static Texts {
    match language {
        Language::De => &DE,
        Language::En => &EN,
    }
}

#[must_use]
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, (name, after))) = rest
        .split_once('{')
        .and_then(|(before, tail)| Some((before, tail.split_once('}')?)))
    {
        filled.push_str(before);
        if let Some((_, value)) = values.iter().find(|(known, _)| *known == name) {
            filled.push_str(value);
        }
        rest = after;
    }
    filled + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_not_searched_for_placeholders() {
        let filled = fill(
            "{name} moved {title}.",
            &[("name", "{title}"), ("title", "Gig")],
        );
        assert_eq!(filled, "{title} moved Gig.");
    }

    #[test]
    fn languages_have_their_own_texts() {
        assert_eq!(texts_in(Language::En).calendar.all_day, "All day");
        assert_eq!(texts_in(Language::De).calendar.all_day, "Ganztägig");
    }
}
