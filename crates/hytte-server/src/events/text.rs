use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub type Title = Text<500>;
pub type Location = Text<1_000>;
pub type Description = Text<20_000>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Text<const MAX: usize>(String);

#[derive(Debug, thiserror::Error)]
#[error("the text is longer than {max} characters")]
pub struct TooLong {
    max: usize,
}

impl<const MAX: usize> Text<MAX> {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn shortened(value: &str) -> Self {
        Self(value.chars().take(MAX).collect())
    }
}

impl<const MAX: usize> TryFrom<String> for Text<MAX> {
    type Error = TooLong;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.chars().count() > MAX {
            return Err(TooLong { max: MAX });
        }
        Ok(Self(value))
    }
}
