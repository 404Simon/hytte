use std::path::Path;

use anyhow::Context;
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use url::Url;

use crate::secrets::read_or_create;

pub const KEY_FILE: &str = "push.key";
const CONTACT: &str = env!("CARGO_PKG_REPOSITORY");
const VALID_FOR: SignedDuration = SignedDuration::from_hours(12);

pub struct Signer(EcdsaKeyPair);

impl Signer {
    pub fn open(data_dir: &Path) -> anyhow::Result<Self> {
        let path = data_dir.join(KEY_FILE);
        let algorithm = &ECDSA_P256_SHA256_FIXED_SIGNING;
        let key = read_or_create(&path, || {
            let key = EcdsaKeyPair::generate_pkcs8(algorithm, &SystemRandom::new())?;
            Ok(key.as_ref().to_vec())
        })?;
        EcdsaKeyPair::from_pkcs8(algorithm, &key)
            .map(Self)
            .with_context(|| format!("{} is not a key", path.display()))
    }

    pub fn public_key(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0.public_key())
    }

    pub fn authorize(&self, endpoint: &Url) -> anyhow::Result<String> {
        let encode = |value: Value| URL_SAFE_NO_PAD.encode(value.to_string());
        let header = encode(json!({ "typ": "JWT", "alg": "ES256" }));
        let claims = encode(json!({
            "aud": endpoint.origin().ascii_serialization(),
            "exp": (Timestamp::now() + VALID_FOR).as_second(),
            "sub": CONTACT,
        }));
        let content = format!("{header}.{claims}");
        let signature = self.0.sign(&SystemRandom::new(), content.as_bytes())?;
        let signature = URL_SAFE_NO_PAD.encode(signature);
        let key = self.public_key();
        Ok(format!("vapid t={content}.{signature}, k={key}"))
    }
}
