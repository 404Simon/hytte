use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ipnet::{IpNet, Ipv4Net, Ipv6Net};

const MAX_FAILURES: u32 = 5;
const WINDOW: Duration = Duration::from_mins(1);

#[derive(Default)]
pub struct LoginLimit(Mutex<HashMap<IpNet, Window>>);

struct Window {
    ends: Instant,
    failures: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Blocked {
    pub retry_after: Duration,
}

impl LoginLimit {
    pub fn count_failure(&self, client: IpAddr, now: Instant) -> Result<(), Blocked> {
        let mut windows = self.windows();
        windows.retain(|_, window| window.ends > now);
        let window = windows.entry(network(client)).or_insert(Window {
            ends: now + WINDOW,
            failures: 0,
        });
        if window.failures == MAX_FAILURES {
            return Err(Blocked {
                retry_after: window.ends - now,
            });
        }
        window.failures += 1;
        Ok(())
    }

    pub fn forgive_failure(&self, client: IpAddr) {
        if let Some(window) = self.windows().get_mut(&network(client)) {
            window.failures = window.failures.saturating_sub(1);
        }
    }

    fn windows(&self) -> MutexGuard<'_, HashMap<IpNet, Window>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn network(client: IpAddr) -> IpNet {
    match client {
        IpAddr::V4(ip) => Ipv4Net::from(ip).into(),
        IpAddr::V6(ip) => Ipv6Net::new_assert(ip, 64).trunc().into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unblocks_a_client_after_a_minute() {
        let limit = LoginLimit::default();
        let client = IpAddr::from([192, 0, 2, 1]);
        let start = Instant::now();
        while limit.count_failure(client, start).is_ok() {}

        let almost = start + Duration::from_secs(59);
        assert_eq!(
            limit.count_failure(client, almost),
            Err(Blocked {
                retry_after: Duration::from_secs(1)
            })
        );
        assert_eq!(
            limit.count_failure(client, start + Duration::from_mins(1)),
            Ok(())
        );
    }
}
