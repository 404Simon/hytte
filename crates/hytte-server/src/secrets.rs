use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, anyhow};
use aws_lc_rs::aead::{AES_256_GCM, Aad, NONCE_LEN, Nonce, RandomizedNonceKey};

pub const KEY_FILE: &str = "secret.key";
const KEY_LEN: usize = 32;

#[derive(Clone)]
pub struct Secrets(Arc<RandomizedNonceKey>);

impl Secrets {
    pub fn open(data_dir: &Path) -> anyhow::Result<Self> {
        let path = data_dir.join(KEY_FILE);
        let key = read_or_create(&path, || {
            let mut key = vec![0; KEY_LEN];
            getrandom::fill(&mut key)?;
            Ok(key)
        })?;
        let key = RandomizedNonceKey::new(&AES_256_GCM, &key)
            .map_err(|_| anyhow!("{} is not a key", path.display()))?;
        Ok(Self(Arc::new(key)))
    }

    pub fn seal(&self, text: &str) -> anyhow::Result<Vec<u8>> {
        let mut sealed = text.as_bytes().to_vec();
        let nonce = self
            .0
            .seal_in_place_append_tag(Aad::empty(), &mut sealed)
            .map_err(|_| anyhow!("encrypt a secret"))?;
        Ok([nonce.as_ref().as_slice(), &sealed].concat())
    }

    pub fn unseal(&self, sealed: &[u8]) -> anyhow::Result<String> {
        let (nonce, text) = sealed
            .split_first_chunk::<NONCE_LEN>()
            .context("a secret is too short")?;
        let mut text = text.to_vec();
        let text = self
            .0
            .open_in_place(Nonce::from(nonce), Aad::empty(), &mut text)
            .map_err(|_| anyhow!("a secret does not fit the key"))?;
        Ok(String::from_utf8(text.to_vec())?)
    }
}

pub fn read_or_create(
    path: &Path,
    create: impl FnOnce() -> anyhow::Result<Vec<u8>>,
) -> anyhow::Result<Vec<u8>> {
    match fs::read(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let content = create()?;
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path)
                .with_context(|| format!("create {}", path.display()))?;
            file.write_all(&content)?;
            file.sync_all()?;
            Ok(content)
        }
        content => content.with_context(|| format!("read {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_opens_only_with_its_key() {
        let dir = tempfile::tempdir().unwrap();
        let sealed = Secrets::open(dir.path()).unwrap().seal("token").unwrap();
        assert!(!sealed.windows(5).any(|part| part == b"token"));
        let reopened = Secrets::open(dir.path()).unwrap();
        assert_eq!(reopened.unseal(&sealed).unwrap(), "token");

        let other = tempfile::tempdir().unwrap();
        let stranger = Secrets::open(other.path()).unwrap();
        assert!(stranger.unseal(&sealed).is_err());
    }
}
