use std::cmp::Ordering;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::sync::Arc;

use crate::error::{Error, Result};

/// How far ahead of this device's wall clock a peer stamp may pull us.
///
/// Ten minutes covers a phone and a laptop that have not synced their clocks
/// tightly, including a bit of drift while both were offline. A stamp further
/// ahead than this is still stored and can still win last-writer-wins — we
/// just refuse to adopt it into our own clock, so one wild clock cannot drag
/// every later edit into the future.
pub const MAX_SKEW_MS: u64 = 10 * 60 * 1000;

/// Wall-clock source. Tests inject a manual clock; the app uses the OS clock.
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}

#[derive(Debug)]
pub struct ManualClock(AtomicU64);

impl ManualClock {
    pub fn new(ms: u64) -> Self {
        ManualClock(AtomicU64::new(ms))
    }

    pub fn set(&self, ms: u64) {
        self.0.store(ms, AtomicOrdering::SeqCst);
    }

    pub fn advance(&self, by: u64) {
        self.0.fetch_add(by, AtomicOrdering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> u64 {
        self.0.load(AtomicOrdering::SeqCst)
    }
}

/// A drift-tolerant hybrid logical timestamp.
///
/// Order is `(millis, counter, device_id)`, greatest wins. The counter keeps
/// a single device strictly increasing when the wall clock stalls or steps
/// backward. `device_id` breaks remaining ties the same way on every device,
/// so two replicas that have seen the same lines always pick the same winner.
#[derive(Clone, Debug, Eq)]
pub struct HlcStamp {
    pub millis: u64,
    pub counter: u32,
    pub device_id: String,
}

impl PartialEq for HlcStamp {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl PartialOrd for HlcStamp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HlcStamp {
    fn cmp(&self, other: &Self) -> Ordering {
        self.millis
            .cmp(&other.millis)
            .then(self.counter.cmp(&other.counter))
            .then(self.device_id.cmp(&other.device_id))
    }
}

impl HlcStamp {
    /// Fixed-width text form. Byte order matches [`Ord`] for any ASCII device id,
    /// which is also how SQLite's BINARY collation compares the column.
    pub fn to_key(&self) -> String {
        format!(
            "{:016x}.{:08x}.{}",
            self.millis, self.counter, self.device_id
        )
    }

    pub fn parse(text: &str) -> Result<Self> {
        let mut parts = text.splitn(3, '.');
        let millis_hex = parts
            .next()
            .ok_or_else(|| Error::new("hlc: missing millis"))?;
        let counter_hex = parts
            .next()
            .ok_or_else(|| Error::new("hlc: missing counter"))?;
        let device_id = parts
            .next()
            .ok_or_else(|| Error::new("hlc: missing device"))?;
        if millis_hex.len() != 16 || counter_hex.len() != 8 || device_id.is_empty() {
            return Err(Error::new(format!("hlc: bad key '{text}'")));
        }
        let millis = u64::from_str_radix(millis_hex, 16)
            .map_err(|_| Error::new(format!("hlc: bad millis '{millis_hex}'")))?;
        let counter = u32::from_str_radix(counter_hex, 16)
            .map_err(|_| Error::new(format!("hlc: bad counter '{counter_hex}'")))?;
        Ok(HlcStamp {
            millis,
            counter,
            device_id: device_id.to_string(),
        })
    }
}

pub struct HlcClock {
    millis: u64,
    counter: u32,
    device_id: String,
    clock: Arc<dyn Clock>,
    max_skew_ms: u64,
}

impl HlcClock {
    pub fn new(device_id: impl Into<String>, clock: Arc<dyn Clock>, max_skew_ms: u64) -> Self {
        HlcClock {
            millis: 0,
            counter: 0,
            device_id: device_id.into(),
            clock,
            max_skew_ms,
        }
    }

    pub fn tick(&mut self) -> HlcStamp {
        let wall = self.clock.now_ms();
        if wall > self.millis {
            self.millis = wall;
            self.counter = 0;
        } else {
            match self.counter.checked_add(1) {
                Some(next) => self.counter = next,
                None => {
                    self.millis = self.millis.saturating_add(1);
                    self.counter = 0;
                }
            }
        }
        HlcStamp {
            millis: self.millis,
            counter: self.counter,
            device_id: self.device_id.clone(),
        }
    }

    /// Adopt a stamp this device itself wrote, even if the wall clock moved
    /// backward while the process was closed. Otherwise a restart could reuse
    /// an id.
    pub fn observe_own(&mut self, stamp: &HlcStamp) {
        self.advance_to(stamp);
    }

    /// Adopt a peer stamp only when it is within the skew bound of our wall
    /// clock. See [`MAX_SKEW_MS`].
    pub fn observe_remote(&mut self, stamp: &HlcStamp) {
        let wall = self.clock.now_ms();
        if stamp.millis > wall.saturating_add(self.max_skew_ms) {
            return;
        }
        self.advance_to(stamp);
    }

    fn advance_to(&mut self, stamp: &HlcStamp) {
        if stamp.millis > self.millis
            || (stamp.millis == self.millis && stamp.counter > self.counter)
        {
            self.millis = stamp.millis;
            self.counter = stamp.counter;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_roundtrip_and_order() {
        let a = HlcStamp {
            millis: 10,
            counter: 1,
            device_id: "phone".into(),
        };
        let b = HlcStamp {
            millis: 10,
            counter: 2,
            device_id: "phone".into(),
        };
        let c = HlcStamp {
            millis: 11,
            counter: 0,
            device_id: "a".into(),
        };
        assert!(a < b && b < c);
        assert_eq!(HlcStamp::parse(&a.to_key()).unwrap(), a);
        // Fixed width: string order matches numeric order.
        assert!(a.to_key() < b.to_key() && b.to_key() < c.to_key());
    }

    #[test]
    fn tick_is_monotonic_when_wall_clock_steps_backward() {
        let clock = Arc::new(ManualClock::new(5_000));
        let mut hlc = HlcClock::new("dev", clock.clone(), MAX_SKEW_MS);
        let first = hlc.tick();
        clock.set(1_000);
        let second = hlc.tick();
        assert!(second > first);
        assert_eq!(second.millis, first.millis);
        assert_eq!(second.counter, first.counter + 1);
    }

    #[test]
    fn remote_within_skew_is_adopted_far_future_is_not() {
        let clock = Arc::new(ManualClock::new(1_000_000));
        let mut hlc = HlcClock::new("laptop", clock.clone(), MAX_SKEW_MS);
        let near = HlcStamp {
            millis: 1_000_000 + 60_000,
            counter: 4,
            device_id: "phone".into(),
        };
        hlc.observe_remote(&near);
        let after_near = hlc.tick();
        assert!(after_near > near);

        let wild = HlcStamp {
            millis: 1_000_000 + MAX_SKEW_MS + 86_400_000,
            counter: 0,
            device_id: "phone".into(),
        };
        hlc.observe_remote(&wild);
        clock.advance(1);
        let after_wild = hlc.tick();
        assert!(after_wild < wild);
        assert!(after_wild.millis < 1_000_000 + MAX_SKEW_MS + 10_000);
    }
}
