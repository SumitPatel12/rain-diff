//! Evict only Rain's disposable pictures and answer diagnostics, on background threads.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

const DAY: u64 = 24 * 60 * 60;
const MIB: u64 = 1024 * 1024;

pub(super) static AVATARS: Cache = Cache::new(512, 32 * MIB, super::avatars::MAX_BYTES, 30, |name| {
    name.strip_suffix(".png")
        .is_some_and(|stem| (1..=64).contains(&stem.len()) && stem.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
});

pub(super) static ANSWERS: Cache = Cache::new(128, 8 * MIB, 8 * MIB, 14, |name| {
    name.strip_prefix("ask-")
        .and_then(|s| s.strip_suffix(".log"))
        .is_some_and(|stem| stem.contains('-') && stem.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))
});

pub(super) fn answer_dir() -> PathBuf {
    rain_comments::store::data_dir().join("logs").join("answers")
}

pub(super) struct Cache {
    files: usize,
    bytes: u64,
    max_entry: u64,
    age: Duration,
    owns: fn(&str) -> bool,
    writes: Mutex<usize>,
}

impl Cache {
    const fn new(files: usize, bytes: u64, max_entry: u64, days: u64, owns: fn(&str) -> bool) -> Self {
        Self {
            files,
            bytes,
            max_entry,
            age: Duration::from_secs(days * DAY),
            owns,
            writes: Mutex::new(0),
        }
    }

    /// Enforce the cache limits at startup. Only files owned by this cache are eligible for removal.
    pub fn sweep(&self, dir: &Path) {
        let mut writes = self.writes.lock().unwrap_or_else(|e| e.into_inner());
        *writes = self.trim(dir, SystemTime::now());
    }

    /// Account for one write. Skip the directory scan while even a maximum-size entry fits.
    pub fn after_write(&self, dir: &Path) {
        let mut writes = self.writes.lock().unwrap_or_else(|e| e.into_inner());
        if *writes > 0 {
            *writes -= 1;
        } else {
            *writes = self.trim(dir, SystemTime::now());
        }
    }

    fn trim(&self, dir: &Path, now: SystemTime) -> usize {
        if !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
            return 0;
        }
        let Ok(entries) = fs::read_dir(dir) else { return 0 };
        let mut keep = BinaryHeap::new();
        let mut total = 0;
        for entry in entries.flatten() {
            if !entry.file_name().to_str().is_some_and(self.owns) {
                continue;
            }
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else { continue };
            if !meta.is_file() {
                continue;
            }
            let Ok(modified) = meta.modified() else { continue };
            let bytes = meta.len();
            if now.duration_since(modified).is_ok_and(|age| age > self.age) || bytes > self.max_entry {
                discard(&path, modified, bytes);
                continue;
            }
            total += bytes;
            keep.push(Reverse((modified, path, bytes)));
            while keep.len() > self.files || total > self.bytes {
                let Reverse((at, path, bytes)) = keep.pop().unwrap();
                total -= bytes;
                discard(&path, at, bytes);
            }
        }
        let slack = ((self.bytes - total) / self.max_entry) as usize;
        (self.files - keep.len()).min(slack).min(16)
    }
}

fn discard(path: &Path, at: SystemTime, bytes: u64) {
    if let Ok(m) = fs::symlink_metadata(path)
        && m.is_file()
        && m.modified().ok() == Some(at)
        && m.len() == bytes
    {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(dir: &Path, name: &str, size: usize, time: SystemTime) {
        let file = dir.join(name);
        fs::write(&file, vec![1; size]).unwrap();
        fs::File::options().write(true).open(file).unwrap().set_modified(time).unwrap();
    }

    #[test]
    fn retention_handles_age_count_bytes_and_a_concurrent_refresh() {
        let dir = crate::tests::temp_dir();
        fs::create_dir_all(&dir).unwrap();
        let now = SystemTime::now();
        let before = |secs| now - Duration::from_secs(secs);
        let cache = Cache::new(3, 10, 10, 1, AVATARS.owns);
        for name in ["me", "review.json", "bad_name.png", "a.png.tmp", "ask-s-t.log"] {
            put(&dir, name, 20, before(2 * DAY));
        }
        fs::create_dir(dir.join("nested.png")).unwrap();
        put(&dir, "expired.png", 1, before(DAY + 1));
        for n in 1..=4 {
            put(&dir, &format!("{n}.png"), 2, before(n));
        }
        cache.trim(&dir, now);
        assert!(!dir.join("expired.png").exists() && !dir.join("4.png").exists());
        assert!(dir.join("3.png").exists());
        put(&dir, "large.png", 7, now);
        cache.trim(&dir, now);
        assert!(!dir.join("2.png").exists() && !dir.join("3.png").exists());
        assert!(dir.join("1.png").exists() && dir.join("large.png").exists());
        discard(&dir.join("large.png"), before(2 * DAY), 7);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 8);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn answer_sweep_keeps_recent_diagnostics_and_other_logs() {
        let dir = crate::tests::temp_dir();
        fs::create_dir_all(&dir).unwrap();
        let now = SystemTime::now();
        for n in 0..160 {
            put(&dir, &format!("ask-s-{n}.log"), 10, now - Duration::from_secs(n));
        }
        put(&dir, "session-12.log", 4, now - Duration::from_secs(90 * DAY));
        ANSWERS.sweep(&dir);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 129);
        assert!(dir.join("session-12.log").exists());
        assert!(dir.join("ask-s-0.log").exists());
        assert!(!dir.join("ask-s-128.log").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn repeated_writes_stay_under_count_and_byte_limits_between_sweeps() {
        let dir = crate::tests::temp_dir();
        fs::create_dir_all(&dir).unwrap();
        let cache = Cache::new(5, 19, 5, 30, AVATARS.owns);
        cache.sweep(&dir);
        for n in 0..100 {
            put(&dir, &format!("{n}.png"), n % 5 + 1, SystemTime::now());
            cache.after_write(&dir);
            let sizes: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().metadata().unwrap().len()).collect();
            assert!(sizes.len() <= 5 && sizes.iter().sum::<u64>() <= 19);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sweeps_skip_links_and_linked_directories() {
        use std::os::unix::fs::symlink;
        let dir = crate::tests::temp_dir();
        let real = dir.join("real");
        fs::create_dir_all(&real).unwrap();
        let old = SystemTime::now() - Duration::from_secs(60 * DAY);
        put(&real, "file.png", 4, old);
        symlink(&real, dir.join("avatars")).unwrap();
        symlink(real.join("file.png"), dir.join("x.png")).unwrap();
        AVATARS.sweep(&dir.join("avatars"));
        AVATARS.sweep(&dir);
        assert!(dir.join("x.png").exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
