use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ipnet::IpNet;

use crate::users::{Email, UserId};

#[derive(Default)]
pub struct Limiter(Mutex<HashMap<Attempt, Window>>);

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Attempt {
    PasswordFrom(IpNet),
    LoginTo(Email),
    PasswordChange(UserId),
    ResetFrom(IpNet),
    InviteEmail(UserId),
}

struct Allowance {
    attempts: u32,
    period: Duration,
}

struct Window {
    ends: Instant,
    attempts: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Blocked {
    pub retry_after: Duration,
}

impl Limiter {
    pub fn count(&self, attempts: &[Attempt], now: Instant) -> Result<(), Blocked> {
        let mut windows = self.windows();
        windows.retain(|_, window| window.ends > now);
        let blocked = attempts
            .iter()
            .filter_map(|attempt| {
                let window = windows.get(attempt)?;
                (window.attempts == attempt.allowance().attempts).then(|| window.ends - now)
            })
            .max();
        if let Some(retry_after) = blocked {
            return Err(Blocked { retry_after });
        }
        for attempt in attempts {
            let ends = now + attempt.allowance().period;
            windows
                .entry(attempt.clone())
                .or_insert(Window { ends, attempts: 0 })
                .attempts += 1;
        }
        Ok(())
    }

    pub fn forgive(&self, attempts: &[Attempt]) {
        let mut windows = self.windows();
        for attempt in attempts {
            if let Some(window) = windows.get_mut(attempt) {
                window.attempts = window.attempts.saturating_sub(1);
            }
        }
    }

    fn windows(&self) -> MutexGuard<'_, HashMap<Attempt, Window>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Attempt {
    const fn allowance(&self) -> Allowance {
        let (attempts, period) = match self {
            Self::PasswordFrom(_) => (5, Duration::from_mins(1)),
            Self::LoginTo(_) | Self::PasswordChange(_) => (100, Duration::from_mins(15)),
            Self::ResetFrom(_) => (5, Duration::from_hours(1)),
            Self::InviteEmail(_) => (20, Duration::from_hours(24)),
        };
        Allowance { attempts, period }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login_from(network: &str) -> [Attempt; 2] {
        [
            Attempt::PasswordFrom(network.parse().unwrap()),
            Attempt::LoginTo("ada@example.org".parse().unwrap()),
        ]
    }

    #[test]
    fn unblocks_a_client_after_a_minute() {
        let limiter = Limiter::default();
        let login = login_from("192.0.2.1/32");
        let start = Instant::now();
        while limiter.count(&login, start).is_ok() {}

        let almost = start + Duration::from_secs(59);
        assert_eq!(
            limiter.count(&login, almost),
            Err(Blocked {
                retry_after: Duration::from_secs(1)
            })
        );
        assert_eq!(
            limiter.count(&login, start + Duration::from_mins(1)),
            Ok(())
        );
    }

    #[test]
    fn one_client_cannot_block_an_account() {
        let limiter = Limiter::default();
        let start = Instant::now();
        for minute in 0..15 {
            let now = start + Duration::from_mins(minute);
            while limiter.count(&login_from("192.0.2.1/32"), now).is_ok() {}
        }

        let last_minute = start + Duration::from_mins(14);
        assert_eq!(
            limiter.count(&login_from("192.0.2.2/32"), last_minute),
            Ok(())
        );
    }
}
