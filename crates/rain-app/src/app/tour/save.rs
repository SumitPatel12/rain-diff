use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use super::Saved;

struct Snapshot {
    path: PathBuf,
    saved: Saved,
}

impl Snapshot {
    fn write(&self) -> io::Result<()> {
        let bytes = serde_json::to_vec_pretty(&self.saved).map_err(io::Error::other)?;
        rain_comments::store::write_atomic(&self.path, &bytes)
    }
}

#[derive(Default)]
struct Mailbox {
    latest: Option<Snapshot>,
    notice: Option<String>,
    failed: bool,
}

impl Mailbox {
    fn report(&mut self, result: &io::Result<()>) -> bool {
        if let Err(e) = result {
            self.notice = Some(format!("Tour progress not saved: {e}"));
        } else if self.failed {
            self.notice = Some("Tour progress saved again".into());
        } else {
            return false;
        }
        self.failed = result.is_err();
        true
    }
}

#[derive(Default)]
pub(super) struct TourSaves {
    state: Arc<Mutex<Mailbox>>,
    tx: Option<SyncSender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl TourSaves {
    /// Keep only the newest unsaved step. Without a window to wake, save synchronously.
    pub(super) fn submit(&mut self, path: PathBuf, saved: Saved, wake: Option<rune::Waker>) {
        let snapshot = Snapshot { path, saved };
        if self.tx.is_none() {
            let Some(wake) = wake else {
                let result = snapshot.write();
                self.state.lock().unwrap().report(&result);
                return;
            };
            if let Err(e) = self.start(wake, Snapshot::write) {
                self.state.lock().unwrap().report(&Err(e));
                return;
            }
        }
        self.state.lock().unwrap().latest = Some(snapshot);
        if let Err(TrySendError::Disconnected(())) = self.tx.as_ref().unwrap().try_send(()) {
            self.finish();
        }
    }

    fn start(&mut self, wake: rune::Waker, mut write: impl FnMut(&Snapshot) -> io::Result<()> + Send + 'static) -> io::Result<()> {
        let (tx, rx) = sync_channel(1);
        let state = self.state.clone();
        let worker = std::thread::Builder::new().name("rain-tour-save".into()).spawn(move || {
            let mut retry = None;
            let mut failures = 0;
            loop {
                let signal = match retry.take() {
                    Some(delay) => rx.recv_timeout(delay),
                    None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
                };
                let closing = matches!(signal, Err(RecvTimeoutError::Disconnected));
                let Some(snapshot) = state.lock().unwrap().latest.take() else {
                    if closing {
                        break;
                    }
                    continue;
                };
                let result = write(&snapshot);
                let mut mailbox = state.lock().unwrap();
                let report = mailbox.report(&result);
                if result.is_err() && mailbox.latest.is_none() && !closing {
                    if let Some(ms) = [250, 1000, 4000].get(failures) {
                        mailbox.latest = Some(snapshot);
                        retry = Some(Duration::from_millis(*ms));
                        failures += 1;
                    } else {
                        failures = 0;
                    }
                } else {
                    failures = 0;
                }
                drop(mailbox);
                if report {
                    wake();
                }
                if closing {
                    break;
                }
            }
        })?;
        self.worker = Some(worker);
        self.tx = Some(tx);
        Ok(())
    }

    pub(super) fn notice(&self) -> Option<String> {
        self.state.lock().unwrap().notice.take()
    }

    /// Wait for the last pending save before closing the window.
    pub(crate) fn finish(&mut self) {
        self.tx.take();
        if let Some(worker) = self.worker.take() {
            if worker.join().is_err() {
                self.state
                    .lock()
                    .unwrap()
                    .report(&Err(io::Error::other("tour save worker stopped")));
            }
            if self.state.lock().unwrap().failed {
                eprintln!("Rain: could not save the latest tour progress");
            }
        }
    }
}

impl Drop for TourSaves {
    fn drop(&mut self) {
        self.finish();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn a_stalled_writer_keeps_one_successor_and_shutdown_persists_it() {
        let path = crate::tests::temp_dir().join("tour.json");
        let (log, writes) = channel();
        let (release, gate) = channel();
        let mut saves = TourSaves::default();
        saves
            .start(Arc::new(|| {}), move |snapshot| {
                let step = snapshot.saved.step;
                log.send(step).unwrap();
                if step == 0 {
                    gate.recv_timeout(Duration::from_secs(10)).unwrap();
                }
                snapshot.write()
            })
            .unwrap();
        let submit = |s: &mut TourSaves, step| {
            s.submit(
                path.clone(),
                Saved {
                    step,
                    ..Default::default()
                },
                None,
            )
        };
        submit(&mut saves, 0);
        assert_eq!(writes.recv_timeout(Duration::from_secs(5)).unwrap(), 0);
        for n in 1..=10_000 {
            submit(&mut saves, n);
        }
        assert_eq!(saves.state.lock().unwrap().latest.as_ref().unwrap().saved.step, 10_000);
        assert!(writes.try_recv().is_err());
        release.send(()).unwrap();
        drop(saves);
        assert_eq!(writes.into_iter().collect::<Vec<_>>(), [10_000]);
        let latest: Saved = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(latest.step, 10_000);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_failed_write_retries_and_wakes_the_window_on_recovery() {
        let path = crate::tests::temp_dir().join("tour.json");
        let (wake, events) = channel();
        let mut saves = TourSaves::default();
        let mut fail = true;
        let (release, gate) = channel();
        saves
            .start(
                Arc::new(move || {
                    let _ = wake.send(());
                }),
                move |snapshot| {
                    if std::mem::take(&mut fail) {
                        return Err(io::Error::other("injected failure"));
                    }
                    gate.recv_timeout(Duration::from_secs(5)).unwrap();
                    snapshot.write()
                },
            )
            .unwrap();
        saves.submit(path.clone(), Saved::default(), None);
        events.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(saves.notice().unwrap().contains("injected failure"));
        release.send(()).unwrap();
        events.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(saves.notice().unwrap().contains("saved again"));
        assert!(path.exists());
        saves.finish();
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
