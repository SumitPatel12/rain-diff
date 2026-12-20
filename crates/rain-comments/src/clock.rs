//! Timestamps in JavaScript's `toISOString` shape and difit-style random ids, without a date or
//! random-number crate.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rain_core::{Presence, PresenceState};

/// A heartbeat remains current through this many whole seconds.
pub const OFFLINE_AFTER_SECS: u64 = 60;

/// The displayed state and the age of its last heartbeat in whole seconds.
/// An absent or unreadable heartbeat leaves the agent offline with no known age.
pub fn presence_status(p: &Presence) -> (PresenceState, Option<u64>) {
    let age = seen_ago(p);
    let state = match age {
        Some(s) if s <= OFFLINE_AFTER_SECS => p.state,
        _ => PresenceState::Offline,
    };
    (state, age)
}

/// Whole seconds since the last heartbeat. Future timestamps count as just seen.
pub fn seen_ago(p: &Presence) -> Option<u64> {
    let then = iso_millis(p.seen_at.as_deref()?)?;
    Some((now_ms() - then).max(0) as u64 / 1000)
}

/// Current time in milliseconds since the Unix epoch.
pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// The current UTC time as `2026-11-06T10:00:00.000Z`.
pub fn now_iso() -> String {
    iso_from_millis(now_ms())
}

/// `ms` since the Unix epoch as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub fn iso_from_millis(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let milli = ms.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{milli:03}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Converts a UTC timestamp (`YYYY-MM-DDTHH:MM:SS[.mmm]Z`) to milliseconds since the Unix epoch.
pub fn iso_millis(s: &str) -> Option<i64> {
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let (hh, mm, ss) = (n(11..13)?, n(14..16)?, n(17..19)?);
    let ms = if s.as_bytes().get(19) == Some(&b'.') {
        n(20..23).unwrap_or(0)
    } else {
        0
    };
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 86_400 + hh * 3600 + mm * 60 + ss) * 1000) + ms)
}

/// Howard Hinnant's days-to-civil conversion.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

const ALPHABET: &[u8; 36] = b"abcdefghijklmnopqrstuvwxyz0123456789";

/// A 16-character `[a-z0-9]` id like difit's `createId`.
pub fn new_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let mut h = blake3::Hasher::new();
    h.update(&nanos.to_le_bytes());
    h.update(&COUNTER.fetch_add(1, Ordering::Relaxed).to_le_bytes());
    h.update(&std::process::id().to_le_bytes());
    h.finalize().as_bytes()[..16]
        .iter()
        .map(|b| ALPHABET[usize::from(*b) % ALPHABET.len()] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_like_to_iso_string() {
        assert_eq!(iso_from_millis(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso_from_millis(1_793_959_200_123), "2026-11-06T10:00:00.123Z");
        assert_eq!(iso_from_millis(951_782_400_000), "2000-02-29T00:00:00.000Z");
        assert_eq!(now_iso().len(), 24);
    }

    #[test]
    fn iso_round_trips() {
        for ms in [0, 951_782_400_000, 1_793_959_200_123] {
            assert_eq!(iso_millis(&iso_from_millis(ms)), Some(ms));
        }
        assert_eq!(iso_millis("1969-12-31T23:59:59Z"), Some(-1_000));
        assert_eq!(iso_millis("nope"), None);
    }

    #[test]
    fn ids_are_distinct_and_difit_shaped() {
        let a = new_id();
        let b = new_id();
        assert_ne!(a, b);
        assert_eq!(a.len(), 16);
        assert!(a.bytes().all(|c| ALPHABET.contains(&c)));
    }
}
