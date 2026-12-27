use std::str::FromStr;
use std::sync::LazyLock;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{Error, PasswordHasher, PasswordVerifier};
use serde::Deserialize;
use sqlx::SqliteExecutor;
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;
use utoipa::ToSchema;

use crate::language::Language;
use crate::users::{Email, Name, Role, User, UserId};

const MIN_LENGTH: usize = 10;

static HASHING: Semaphore = Semaphore::const_new(4);

static NOBODY: LazyLock<Result<String, Error>> = LazyLock::new(|| hash("nobody"));

#[derive(Deserialize, ToSchema)]
#[serde(try_from = "String")]
pub struct NewPassword(String);

#[derive(Debug, thiserror::Error)]
#[error("a password needs at least {MIN_LENGTH} characters")]
pub struct TooShort;

impl FromStr for NewPassword {
    type Err = TooShort;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.chars().count() < MIN_LENGTH {
            return Err(TooShort);
        }
        Ok(Self(value.to_owned()))
    }
}

impl TryFrom<String> for NewPassword {
    type Error = TooShort;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl NewPassword {
    pub async fn hash(self) -> anyhow::Result<String> {
        Ok(queued(&HASHING, move || hash(&self.0)).await??)
    }
}

pub async fn verify(password: String, hash: String) -> anyhow::Result<bool> {
    Ok(queued(&HASHING, move || matches(&password, &hash)).await??)
}

pub async fn verify_nobody(password: String) -> anyhow::Result<()> {
    queued(&HASHING, move || {
        matches(&password, NOBODY.as_ref().map_err(Clone::clone)?)
    })
    .await??;
    Ok(())
}

pub async fn store(
    db: impl SqliteExecutor<'_>,
    user_id: UserId,
    password_hash: String,
) -> sqlx::Result<User> {
    sqlx::query_as!(
        User,
        r#"UPDATE users SET password_hash = ? WHERE id = ?
           RETURNING id AS "id: UserId", email AS "email: Email", name AS "name: Name", role AS "role: Role", language AS "language: Language""#,
        password_hash,
        user_id
    )
    .fetch_one(db)
    .await
}

async fn queued<T: Send + 'static>(
    slots: &'static Semaphore,
    work: impl FnOnce() -> T + Send + 'static,
) -> anyhow::Result<T> {
    let slot = slots.acquire().await?;
    Ok(spawn_blocking(move || {
        let _slot = slot;
        work()
    })
    .await?)
}

fn hash(password: &str) -> Result<String, Error> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

fn matches(password: &str, hash: &str) -> Result<bool, Error> {
    match Argon2::default().verify_password(password.as_bytes(), &PasswordHash::new(hash)?) {
        Ok(()) => Ok(true),
        Err(Error::PasswordInvalid) => Ok(false),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn work_waits_for_a_free_slot() {
        static SLOTS: Semaphore = Semaphore::const_new(2);
        let running = Arc::new(AtomicUsize::new(0));
        let most = Arc::new(AtomicUsize::new(0));
        let jobs: Vec<_> = (0..6)
            .map(|_| {
                let (running, most) = (running.clone(), most.clone());
                tokio::spawn(queued(&SLOTS, move || {
                    most.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(20));
                    running.fetch_sub(1, Ordering::SeqCst);
                }))
            })
            .collect();

        for job in jobs {
            job.await.unwrap().unwrap();
        }

        assert_eq!(most.load(Ordering::SeqCst), 2);
    }
}
