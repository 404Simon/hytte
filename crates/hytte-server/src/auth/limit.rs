use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ipnet::{IpNet, Ipv4Net, Ipv6Net};

use crate::users::{Email, UserId};

#[derive(Default)]
pub struct LoginLimit(Mutex<HashMap<Subject, Window>>);

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Guess {
    Login(Email),
    PasswordChange(UserId),
}

#[derive(PartialEq, Eq, Hash)]
enum Subject {
    Network(IpNet),
    Guess(Guess),
}

struct Allowance {
    failures: u32,
    period: Duration,
}

struct Window {
    ends: Instant,
    failures: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Blocked {
    pub retry_after: Duration,
}

impl LoginLimit {
    pub fn count_failure(
        &self,
        client: IpAddr,
        guess: &Guess,
        now: Instant,
    ) -> Result<(), Blocked> {
        let mut windows = self.windows();
        windows.retain(|_, window| window.ends > now);
        let subjects = subjects(client, guess);
        let blocked = subjects
            .iter()
            .filter_map(|subject| {
                let window = windows.get(subject)?;
                (window.failures == subject.allowance().failures).then(|| window.ends - now)
            })
            .max();
        if let Some(retry_after) = blocked {
            return Err(Blocked { retry_after });
        }
        for subject in subjects {
            let ends = now + subject.allowance().period;
            windows
                .entry(subject)
                .or_insert(Window { ends, failures: 0 })
                .failures += 1;
        }
        Ok(())
    }

    pub fn forgive_failure(&self, client: IpAddr, guess: &Guess) {
        let mut windows = self.windows();
        for subject in subjects(client, guess) {
            if let Some(window) = windows.get_mut(&subject) {
                window.failures = window.failures.saturating_sub(1);
            }
        }
    }

    fn windows(&self) -> MutexGuard<'_, HashMap<Subject, Window>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Subject {
    const fn allowance(&self) -> Allowance {
        match self {
            Self::Network(_) => Allowance {
                failures: 5,
                period: Duration::from_mins(1),
            },
            Self::Guess(_) => Allowance {
                failures: 100,
                period: Duration::from_mins(15),
            },
        }
    }
}

fn subjects(client: IpAddr, guess: &Guess) -> [Subject; 2] {
    let network = match client {
        IpAddr::V4(ip) => Ipv4Net::from(ip).into(),
        IpAddr::V6(ip) => Ipv6Net::new_assert(ip, 64).trunc().into(),
    };
    [Subject::Network(network), Subject::Guess(guess.clone())]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login() -> Guess {
        Guess::Login("ada@example.org".parse().unwrap())
    }

    #[test]
    fn unblocks_a_client_after_a_minute() {
        let limit = LoginLimit::default();
        let client = IpAddr::from([192, 0, 2, 1]);
        let guess = login();
        let start = Instant::now();
        while limit.count_failure(client, &guess, start).is_ok() {}

        let almost = start + Duration::from_secs(59);
        assert_eq!(
            limit.count_failure(client, &guess, almost),
            Err(Blocked {
                retry_after: Duration::from_secs(1)
            })
        );
        assert_eq!(
            limit.count_failure(client, &guess, start + Duration::from_mins(1)),
            Ok(())
        );
    }

    #[test]
    fn one_client_cannot_block_an_account() {
        let limit = LoginLimit::default();
        let guess = login();
        let start = Instant::now();
        for minute in 0..15 {
            let now = start + Duration::from_mins(minute);
            while limit
                .count_failure(IpAddr::from([192, 0, 2, 1]), &guess, now)
                .is_ok()
            {}
        }

        let other = IpAddr::from([192, 0, 2, 2]);
        let last_minute = start + Duration::from_mins(14);
        assert_eq!(limit.count_failure(other, &guess, last_minute), Ok(()));
    }
}
