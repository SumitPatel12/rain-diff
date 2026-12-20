use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};

use rain_core::{FileDiff, FileStatus, Side};
use rain_diffview::PreparedTexts;
use rain_git::{GitError, Resolved};

const MIB: usize = 1024 * 1024;
const SIDE_BYTES: usize = 8 * MIB;
const FILE_BYTES: usize = 32 * MIB;
pub(super) const BATCH: usize = 16;

pub(super) struct Budget {
    pub limit: usize,
    pub used: AtomicUsize,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            limit: 128 * MIB,
            used: AtomicUsize::new(0),
        }
    }
}

// The reservation moves with the result until the last view folds or a load replaces it.
pub(super) struct Reservation {
    budget: Arc<Budget>,
    pub bytes: usize,
}

fn full() -> io::Error {
    io::ErrorKind::FileTooLarge.into()
}

impl Reservation {
    fn grow(&mut self, n: usize) -> io::Result<()> {
        self.budget
            .used
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                used.checked_add(n).filter(|next| *next <= self.budget.limit)
            })
            .map_err(|_| full())?;
        self.bytes += n;
        Ok(())
    }

    fn release(&mut self, n: usize) {
        self.bytes -= n;
        let prev = self.budget.used.fetch_sub(n, Ordering::Relaxed);
        debug_assert!(prev >= n);
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        self.release(self.bytes);
    }
}

struct Input<'a> {
    raw: Vec<u8>,
    charge: &'a mut Reservation,
    cancelled: &'a AtomicBool,
}

impl Write for Input<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let len = self
            .raw
            .len()
            .checked_add(bytes.len())
            .filter(|n| *n <= SIDE_BYTES)
            .ok_or_else(full)?;
        if len > self.raw.capacity() {
            let cap = len.next_power_of_two();
            self.charge.grow(cap - self.raw.capacity())?;
            self.raw.try_reserve_exact(cap - self.raw.len()).map_err(io::Error::other)?;
            if self.raw.capacity() > cap {
                self.charge.grow(self.raw.capacity() - cap)?;
            }
        }
        self.raw.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Input<'_> {
    fn decode(self) -> io::Result<Arc<str>> {
        let Self { raw, charge, .. } = self;
        // Keep the three-view allowance even though the views now share one index.
        let lines = memchr::memchr_iter(b'\n', &raw).count() + usize::from(!raw.is_empty() && !raw.ends_with(b"\n"));
        let indexes = if lines == 0 { 0 } else { 3 * 8 * lines.max(4).next_power_of_two() };
        let valid = std::str::from_utf8(&raw).ok();
        let size = valid.map_or_else(
            || {
                raw.utf8_chunks()
                    .map(|c| c.valid().len() + 3 * usize::from(!c.invalid().is_empty()))
                    .sum()
            },
            str::len,
        );
        let retained = charge.bytes - raw.capacity() + size + indexes;
        if retained > FILE_BYTES {
            return Err(full());
        }
        charge.grow(size + indexes + if valid.is_none() { size } else { 0 })?;
        let text = if let Some(s) = valid {
            Arc::from(s)
        } else {
            let mut decoded = String::with_capacity(size);
            for chunk in raw.utf8_chunks() {
                decoded.push_str(chunk.valid());
                if !chunk.invalid().is_empty() {
                    decoded.push(char::REPLACEMENT_CHARACTER);
                }
            }
            Arc::from(decoded.as_str())
        };
        drop(raw);
        charge.release(charge.bytes - retained);
        Ok(text)
    }
}

pub(super) struct Job {
    pub file: usize,
    pub cancel: Arc<AtomicBool>,
    pub dir: PathBuf,
    pub resolved: Resolved,
    pub diff: Arc<FileDiff>,
    pub budget: Arc<Budget>,
}

pub(super) struct Texts {
    pub prepared: PreparedTexts,
    pub charge: Reservation,
}

pub(super) struct Completion {
    pub file: usize,
    pub cancel: Arc<AtomicBool>,
    pub result: Result<Texts, GitError>,
}

impl Job {
    fn read(&self) -> Result<Texts, GitError> {
        let mut charge = Reservation {
            budget: self.budget.clone(),
            bytes: 0,
        };
        let mut side = |side, path: &str| {
            if self.cancel.load(Ordering::Relaxed) {
                return Err(GitError::Io(io::ErrorKind::BrokenPipe.into()));
            }
            let mut input = Input {
                raw: Vec::new(),
                charge: &mut charge,
                cancelled: &self.cancel,
            };
            rain_git::copy_blob(&self.dir, self.resolved.rev(side), path, &mut input)?;
            Ok(input.decode()?)
        };
        let f = &self.diff;
        let old = (f.status != FileStatus::Added)
            .then(|| side(Side::Old, f.old_path.as_deref().unwrap_or(&f.path)))
            .transpose()?;
        let new = (f.status != FileStatus::Deleted).then(|| side(Side::New, &f.path)).transpose()?;
        if self.cancel.load(Ordering::Relaxed) {
            return Err(GitError::Io(io::ErrorKind::BrokenPipe.into()));
        }
        Ok(Texts {
            prepared: PreparedTexts::new(old, new),
            charge,
        })
    }

    pub fn run(self) -> Completion {
        let result = self.read();
        Completion {
            file: self.file,
            cancel: self.cancel,
            result,
        }
    }
}

pub(super) struct Readers {
    pub jobs: SyncSender<Job>,
    pub results: Receiver<Completion>,
}

impl Readers {
    pub fn start(wake: rune::Waker) -> io::Result<Self> {
        let (jobs, work) = sync_channel::<Job>(BATCH);
        let work = Arc::new(Mutex::new(work));
        let (done, results) = sync_channel(BATCH);
        for i in 0..4 {
            let (work, done, wake) = (work.clone(), done.clone(), wake.clone());
            let started = std::thread::Builder::new().name("rain-whole".into()).spawn(move || {
                loop {
                    let job = work.lock().unwrap_or_else(|e| e.into_inner()).recv();
                    let Ok(job) = job else { break };
                    if done.send(job.run()).is_err() {
                        break;
                    }
                    wake();
                }
            });
            if let Err(e) = started {
                if i == 0 {
                    return Err(e);
                }
                break;
            }
        }
        Ok(Self { jobs, results })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{FRAME_BYTES, WholeFiles};
    use super::*;

    fn lease(budget: &Arc<Budget>) -> Reservation {
        Reservation {
            budget: budget.clone(),
            bytes: 0,
        }
    }

    #[test]
    fn lossy_text_index_overhead_and_short_reads_are_charged() {
        let budget = Arc::new(Budget::default());
        let cancelled = AtomicBool::new(false);
        let mut charge = lease(&budget);
        let mut input = Input {
            raw: Vec::new(),
            charge: &mut charge,
            cancelled: &cancelled,
        };
        input.write_all(b"a\xf0").unwrap();
        input.write_all(b"\x9f\x94\x8e\xff\r\n").unwrap();
        let text = input.decode().unwrap();
        assert_eq!(&*text, "a🔎�\r\n");
        assert_eq!(charge.bytes, text.len() + 4 * 3 * 8);
        let mut input = Input {
            raw: Vec::new(),
            charge: &mut charge,
            cancelled: &cancelled,
        };
        input.write_all(&vec![b'\n'; 2 * MIB]).unwrap();
        assert_eq!(input.decode().unwrap_err().kind(), io::ErrorKind::FileTooLarge);
        drop(charge);
        assert_eq!(budget.used.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn cancellation_and_limit_plus_one_stop_before_growing_the_buffer() {
        let budget = Arc::new(Budget::default());
        let cancelled = AtomicBool::new(false);
        let mut charge = lease(&budget);
        let mut input = Input {
            raw: Vec::new(),
            charge: &mut charge,
            cancelled: &cancelled,
        };
        io::copy(&mut io::Read::take(io::repeat(b'a'), SIDE_BYTES as u64), &mut input).unwrap();
        assert_eq!(input.write_all(b"x").unwrap_err().kind(), io::ErrorKind::FileTooLarge);
        cancelled.store(true, Ordering::Relaxed);
        assert_eq!(input.write_all(b"x").unwrap_err().kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(input.raw.len(), SIDE_BYTES);
        assert_eq!(charge.bytes, SIDE_BYTES);
        drop(charge);
        assert_eq!(budget.used.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn only_four_of_sixteen_concurrent_reservations_fit() {
        let budget = Arc::new(Budget {
            limit: 4096,
            ..Default::default()
        });
        let gate = std::sync::Barrier::new(16);
        let successes = AtomicUsize::new(0);
        std::thread::scope(|threads| {
            for _ in 0..16 {
                threads.spawn(|| {
                    let mut charge = lease(&budget);
                    if charge.grow(1024).is_ok() {
                        successes.fetch_add(1, Ordering::Relaxed);
                    }
                    gate.wait();
                    let peak = budget.used.load(Ordering::Relaxed);
                    gate.wait();
                    assert_eq!(peak, 4096);
                });
            }
        });
        assert_eq!(successes.load(Ordering::Relaxed), 4);
        assert_eq!(budget.used.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn frame_limits_bound_work_and_a_single_large_file_still_progresses() {
        let mut whole = WholeFiles::default();
        let mut sizes = vec![0; BATCH];
        sizes.extend([FRAME_BYTES, 1, FRAME_BYTES + 1, 1]);
        for (file, n) in sizes.into_iter().enumerate() {
            let mut charge = lease(&whole.budget);
            charge.grow(n).unwrap();
            whole.ready.push_back(Completion {
                file,
                cancel: Arc::default(),
                result: Ok(Texts {
                    prepared: PreparedTexts::default(),
                    charge,
                }),
            });
        }
        assert_eq!(whole.next_frame().len(), BATCH);
        for file in BATCH..BATCH + 4 {
            let frame = whole.next_frame();
            assert_eq!(frame.len(), 1);
            assert_eq!(frame[0].file, file);
        }
        assert_eq!(whole.budget.used.load(Ordering::Relaxed), 0);
    }
}
