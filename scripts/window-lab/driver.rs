use super::*;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;
static STEP: AtomicUsize = AtomicUsize::new(0);
static INPUT: AtomicUsize = AtomicUsize::new(0);
pub static WAKE: OnceLock<rune::Waker> = OnceLock::new();

#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {
    fn CACurrentMediaTime() -> f64;
}
pub fn now() -> f64 {
    unsafe { CACurrentMediaTime() }
}
pub fn mark(name: &str) {
    eprintln!("LAB {name} {}", now());
}

#[unsafe(no_mangle)]
pub extern "C" fn rain_lab_pending() -> bool {
    INPUT.load(Ordering::SeqCst) != 0
}

#[unsafe(no_mangle)]
pub extern "C" fn rain_lab_input() -> usize {
    INPUT.swap(0, Ordering::SeqCst)
}

pub fn poll(s: &mut App, tx: &mut Tx) -> bool {
    if s.phase != Phase::Ready {
        return false;
    }
    match STEP.load(Ordering::SeqCst) {
        0 => {
            STEP.store(1, Ordering::SeqCst);
            let w = WAKE.get().unwrap().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(220));
                STEP.store(2, Ordering::SeqCst);
                w();
            });
        }
        2 => {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut h = DefaultHasher::new();
            (&s.keys, &s.hashes, &s.tags).hash(&mut h);
            let files = s.diff.files();
            let i = files.iter().enumerate().max_by_key(|(_, f)| f.lines.len()).unwrap().0;
            eprintln!(
                "LAB review {} {} {} {} {} {} {}",
                now(),
                s.keys.len(),
                files.iter().map(|f| f.lines.len()).sum::<usize>(),
                h.finish(),
                i,
                s.window_width,
                s.window_height
            );
            if std::env::var_os("START_ONLY").is_some() {
                std::process::exit(0);
            }
            STEP.store(3, Ordering::SeqCst);
            s.diff.set_collapsed(i, false);
            s.goto_file(i, tx);
            let w = WAKE.get().unwrap().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(440));
                let mut t = Instant::now();
                for i in 1..=130 {
                    std::thread::sleep(Duration::from_secs_f64(i as f64 / 60.).saturating_sub(t.elapsed()));
                    while INPUT.load(Ordering::SeqCst) != 0 {
                        w();
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    if t.elapsed().as_secs_f64() > i as f64 / 60. + 0.008 {
                        t = Instant::now() - Duration::from_secs_f64(i as f64 / 60.);
                    }
                    eprintln!("LAB tick {i} {}", now());
                    let old = INPUT.swap(i, Ordering::SeqCst);
                    if old != 0 {
                        eprintln!("LAB missed {old}");
                    }
                    w();
                }
                std::thread::sleep(Duration::from_millis(300));
                STEP.store(4, Ordering::SeqCst);
                w();
            });
            return true;
        }
        3 | 4 => {
            eprintln!("LAB offset {} {} {}", now(), s.active().scroll_offset(), s.active().row_count());
            if STEP.load(Ordering::SeqCst) == 4 {
                std::process::exit(0);
            }
        }
        _ => (),
    }
    false
}

static DRAW: AtomicUsize = AtomicUsize::new(0);
#[unsafe(no_mangle)]
pub extern "C" fn rain_lab_tag() -> usize {
    DRAW.load(Ordering::SeqCst)
}
#[unsafe(no_mangle)]
pub extern "C" fn rain_lab_draw(i: usize) {
    DRAW.store(i + 1, Ordering::SeqCst);
}
