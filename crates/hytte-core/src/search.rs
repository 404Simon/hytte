use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

pub struct SearchIndex(Vec<String>);

impl SearchIndex {
    pub fn new(texts: impl IntoIterator<Item = String>) -> Self {
        Self(
            texts
                .into_iter()
                .map(|text| word_starts(&text).concat())
                .collect(),
        )
    }

    #[must_use]
    pub fn find(&self, query: &str) -> Vec<usize> {
        let wanted = word_starts(query);
        self.0
            .iter()
            .enumerate()
            .filter(|(_, text)| wanted.iter().all(|start| text.contains(start)))
            .map(|(index, _)| index)
            .collect()
    }
}

fn word_starts(text: &str) -> Vec<String> {
    text.nfkd()
        .filter(|letter| !is_combining_mark(*letter))
        .flat_map(char::to_uppercase)
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| format!(" {word}"))
        .collect()
}
