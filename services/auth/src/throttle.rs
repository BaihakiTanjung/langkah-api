//! Failed-login throttle: 5 misses per email per 15 minutes.
//!
//! `ponytail:` in-process `Mutex<HashMap>`, so the limit is per pod, not per
//! cluster — two replicas mean a 10-attempt budget. `auth` runs one replica,
//! and the map is swept on every insert so it cannot grow unbounded. Upgrade
//! path when replicas > 1: the same 15 lines against `redis-service` (already
//! in `langkah-cache`), key `langkah:auth:fail:{email}` with `INCR` + `EXPIRE`.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const MAX_FAILURES: u32 = 5;
const WINDOW: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
pub struct LoginThrottle {
    /// email (lowercased) -> (count, window start)
    hits: Mutex<HashMap<String, (u32, Instant)>>,
}

impl LoginThrottle {
    pub fn new() -> Self {
        Self::default()
    }

    /// True when this email has already burned its budget. Called before the
    /// password is even verified, so a locked-out attacker learns nothing from
    /// the timing of the answer.
    pub fn is_blocked(&self, email: &str) -> bool {
        let key = email.trim().to_lowercase();
        let mut hits = self.hits.lock().expect("lock");
        match hits.get(&key) {
            Some((count, since)) if since.elapsed() < WINDOW => *count >= MAX_FAILURES,
            Some(_) => {
                hits.remove(&key);
                false
            }
            None => false,
        }
    }

    pub fn record_failure(&self, email: &str) {
        let key = email.trim().to_lowercase();
        let mut hits = self.hits.lock().expect("lock");
        // Sweep expired windows so a bot spraying random emails cannot grow the
        // map without bound. O(n) per failure is fine at this table size.
        hits.retain(|_, (_, since)| since.elapsed() < WINDOW);
        let entry = hits.entry(key).or_insert((0, Instant::now()));
        entry.0 += 1;
    }

    /// A successful login clears the counter: the legitimate user should not
    /// stay throttled by their own earlier typos.
    pub fn record_success(&self, email: &str) {
        self.hits
            .lock()
            .expect("lock")
            .remove(&email.trim().to_lowercase());
    }
}
