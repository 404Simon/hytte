use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

static ENGLISH: LazyLock<Texts> = LazyLock::new(|| parse(include_str!("../../../locales/en.json")));
static GERMAN: LazyLock<Texts> = LazyLock::new(|| parse(include_str!("../../../locales/de.json")));

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Language {
    De,
    En,
}

#[derive(Deserialize)]
pub struct Texts {
    pub email: EmailTexts,
    pub calendar: CalendarTexts,
}

#[derive(Deserialize)]
pub struct CalendarTexts {
    pub busy: String,
    pub untitled: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmailTexts {
    pub invite: EmailText,
    pub project_invite: EmailText,
    pub project_invite_new_account: EmailText,
    pub password_reset: EmailText,
}

#[derive(Deserialize)]
pub struct EmailText {
    pub subject: String,
    pub body: String,
}

impl Language {
    pub fn texts(self) -> &'static Texts {
        match self {
            Self::De => &GERMAN,
            Self::En => &ENGLISH,
        }
    }
}

fn parse(json: &str) -> Texts {
    serde_json::from_str(json).expect("the texts are complete")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::Value;

    #[test]
    fn both_languages_have_the_same_texts() {
        let [english, german] = [
            include_str!("../../../locales/en.json"),
            include_str!("../../../locales/de.json"),
        ]
        .map(|json| {
            let mut placeholders = BTreeMap::new();
            collect("", &serde_json::from_str(json).unwrap(), &mut placeholders);
            placeholders
        });

        assert_eq!(english, german);
    }

    fn collect(path: &str, texts: &Value, placeholders: &mut BTreeMap<String, Vec<String>>) {
        if let Some(texts) = texts.as_object() {
            for (key, value) in texts {
                collect(&format!("{path}.{key}"), value, placeholders);
            }
            return;
        }
        let mut names: Vec<_> = texts
            .as_str()
            .unwrap()
            .split('{')
            .skip(1)
            .map(|rest| rest.split('}').next().unwrap().to_owned())
            .collect();
        names.sort_unstable();
        placeholders.insert(path.to_owned(), names);
    }
}
