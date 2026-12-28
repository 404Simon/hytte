use std::collections::HashMap;
use std::sync::Arc;

use hytte_client::Error;
use hytte_client::types::Language;
use hytte_texts::Phrases;

pub type Result<T> = std::result::Result<T, Arc<Failure>>;

#[derive(Debug, thiserror::Error, uniffi::Object)]
#[error(transparent)]
#[uniffi::export(Display)]
pub struct Failure(Error);

impl Failure {
    pub fn new(error: impl Into<Error>) -> Arc<Self> {
        Arc::new(Self(error.into()))
    }
}

#[uniffi::export]
impl Failure {
    #[must_use]
    pub fn explain(&self, language: Language, messages: &HashMap<u16, String>) -> String {
        let messages: Vec<_> = messages
            .iter()
            .map(|(status, message)| (*status, message.as_str()))
            .collect();
        Phrases::new(language).error(&self.0, &messages)
    }
}
