use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

pub struct Token {
    pub secret: String,
    pub hash: Vec<u8>,
}

impl Token {
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes)?;
        let secret = URL_SAFE_NO_PAD.encode(bytes);
        let hash = hash(&secret);
        Ok(Self { secret, hash })
    }
}

pub fn hash(secret: &str) -> Vec<u8> {
    Sha256::digest(secret).to_vec()
}
