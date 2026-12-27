use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ipnet::{IpNet, Ipv4Net, Ipv6Net};

use crate::users::Email;

#[derive(Default)]
pub struct LoginLimit(Mutex<HashMap<Subject, Window>>);

#[derive(PartialEq, Eq, Hash)]
enum Subject {
    Network(IpNet),
    Account(Email),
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
        account: &Email,
        now: Instant,
    ) -> Result<(), Blocked> {
        let mut windows = self.windows();
        windows.retain(|_, window| window.ends > now);
        let subjects = subjects(client, account);
        let blocked = subjects
            .iter()
            .filter_map(|subject| {
                let window = windows.get(subject)?;
                (window.failures == subject.allowance().0).then(|| window.ends - now)
            })
            .max();
        if let Some(retry_after) = blocked {
            return Err(Blocked { retry_after });
        }
        for subject in subjects {
            let ends = now + subject.allowance().1;
            windows
                .entry(subject)
                .or_insert(Window { ends, failures: 0 })
                .failures += 1;
        }
        Ok(())
    }

    pub fn forgive_failure(&self, client: IpAddr, account: &Email) {
        let mut windows = self.windows();
        for subject in subjects(client, account) {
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
    const fn allowance(&self) -> (u32, Duration) {
        match self {
            Self::Network(_) => (5, Duration::from_mins(1)),
            Self::Account(_) => (20, Duration::from_mins(15)),
        }
    }
}

fn subjects(client: IpAddr, account: &Email) -> [Subject; 2] {
    let network = match client {
        IpAddr::V4(ip) => Ipv4Net::from(ip).into(),
        IpAddr::V6(ip) => Ipv6Net::new_assert(ip, 64).trunc().into(),
    };
    [Subject::Network(network), Subject::Account(account.clone())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unblocks_a_client_after_a_minute() {
        let limit = LoginLimit::default();
        let client = IpAddr::from([192, 0, 2, 1]);
        let account = "ada@example.org".parse().unwrap();
        let start = Instant::now();
        while limit.count_failure(client, &account, start).is_ok() {}

        let almost = start + Duration::from_secs(59);
        assert_eq!(
            limit.count_failure(client, &account, almost),
            Err(Blocked {
                retry_after: Duration::from_secs(1)
            })
        );
        assert_eq!(
            limit.count_failure(client, &account, start + Duration::from_mins(1)),
            Ok(())
        );
    }
}
