use super::*;
use std::cell::Cell;
use std::time::{Duration, Instant};

thread_local! {
    static POLL: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

fn timed_frame(rt: &mut Runtime<App>) -> (Duration, Duration) {
    POLL.set(Duration::ZERO);
    let start = Instant::now();
    rt.frame(1.0 / 60.0);
    (start.elapsed(), POLL.get())
}

fn generated(files: usize, lines: usize, line: &str, added: usize) -> PathBuf {
    let dir = empty_repo();
    let pad = line.repeat(lines);
    for change in ["before", "after"] {
        for f in 0..files {
            std::fs::write(dir.join(format!("f{f}.txt")), format!("{pad}{f} {change}\n{pad}")).unwrap();
        }
        if change == "after" {
            for i in 0..added {
                std::fs::write(dir.join(format!("added-{i:03}.txt")), format!("added file {i} with content\n")).unwrap();
            }
        }
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-qm", change]);
    }
    dir
}

fn reverse_filter(rt: &mut Runtime<App>, enabled: bool) {
    rt.update(|s, _| {
        s.filter.subset = enabled.then(|| crate::app::Subset::new(s, (0..s.keys.len()).rev().collect(), None));
        s.apply_split();
    });
}

fn trace(dir: &Path, name: &str, repeats: usize) {
    let mut rt = threaded(dir);
    if std::env::var_os("RAIN_PROFILE_SUBSET").is_some() {
        reverse_filter(&mut rt, true);
    }
    rt.poll = Some(|s: &mut App, _, tx| {
        let start = Instant::now();
        let changed = s.poll(tx);
        POLL.set(POLL.get() + start.elapsed());
        changed
    });
    settle(&mut rt);
    let open = |s: &App| (0..s.keys.len()).filter(|&i| s.diff.expandable(i)).count();
    for run in 0..repeats {
        let start = Instant::now();
        rt.update(|s, tx| s.expand_all_context(tx));
        let submit = start.elapsed();
        let mut count = 0;
        let mut other = Duration::ZERO;
        let mut frames = Vec::new();
        while !rt.state.status.starts_with("Whole file:") {
            assert!(start.elapsed().as_secs() < 60, "{name}: {}", rt.state.status);
            let (elapsed, poll) = timed_frame(&mut rt);
            let after = open(&rt.state);
            if count != after {
                frames.push((after - count, elapsed.as_micros(), poll.as_micros(), rt.state.diff.row_count()));
                count = after;
            } else {
                other = other.max(elapsed);
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let total = start.elapsed();
        assert!(count > 0, "{name}: {}", rt.state.status);
        assert!(
            !rt.state.status.contains("unreadable") && !rt.state.status.contains("memory limit"),
            "{}",
            rt.state.status
        );
        assert_eq!(
            (0..rt.state.active().files().len())
                .filter(|&i| rt.state.active().expandable(i))
                .count(),
            count
        );
        for _ in 0..5 {
            other = other.max(timed_frame(&mut rt).0);
        }
        let close = Instant::now();
        rt.update(|s, tx| s.collapse_all_context(tx));
        timed_frame(&mut rt);
        let fold = close.elapsed();
        println!(
            "TRACE {name} {run} open={count} submit={} total={} other={} fold={} frames={frames:?}",
            submit.as_micros(),
            total.as_micros(),
            other.as_micros(),
            fold.as_micros()
        );
        settle(&mut rt);
        assert_eq!(open(&rt.state), 0);
        assert_eq!(rt.state.text_usage(), 0);
        if let Ok(limit) = std::env::var("RAIN_FRAME_LIMIT_US") {
            let limit = limit.parse::<u128>().unwrap();
            let peak = frames.iter().map(|f| f.1).max().unwrap();
            assert!(
                submit.max(other).max(fold).as_micros() < limit,
                "{name} submit, waiting or fold over {limit} us"
            );
            assert!(peak < limit, "{name} install {peak} us, limit {limit} us");
        }
    }
}

#[test]
#[ignore = "release frame trace, run serially"]
fn whole_file_frame_profile() {
    let repeats = std::env::var("RAIN_RUNS").map_or(3, |s| s.parse::<usize>().unwrap());
    assert!(repeats > 0);
    if let Some(path) = std::env::var_os("RAIN_WHOLE_REPO") {
        trace(Path::new(&path), "repo", repeats);
        return;
    }
    for (name, files, lines, line) in [
        ("eight", 8, 3000, "one line of unchanged text\n"),
        ("dense", 1, 125000, "x\n"),
        (
            "wide",
            1,
            30000,
            "pub fn unchanged() -> bool { true } // a long line of context with some text\n",
        ),
        ("tight", 4, 249999, "x\n"),
        ("limit", 5, 262140, "\n"),
        ("scattered", 20, 65530, "\n"),
        ("tabs", 1, 50000, &format!("{}\n", "abcd\t".repeat(16))),
        ("unicode", 1, 50000, "👩‍💻\t안녕 दुनिया ありがとう 😊 Straße\n"),
    ] {
        let dir = generated(files, lines, line, 0);
        trace(&dir, name, repeats);
        std::fs::remove_dir_all(dir).unwrap();
    }
    let dir = generated(5, 262140, "\n", 300);
    trace(&dir, "crowded", repeats);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn large_expansions_keep_the_cursor_aligned_after_far_jumps_and_resizes() {
    let dir = generated(20, 2500, "x\n", 0);
    let mut rt = threaded(&dir);
    for viewport in [(1600.0, 1000.0), (960.0, 540.0)] {
        rt.set_viewport(viewport, 1.0);
        settle(&mut rt);
        rt.update(|s, tx| s.expand_all_context(tx));
        wait(&mut rt, &|s| s.status == "Whole file: 20 files open");
        assert_eq!(rt.state.status, "Whole file: 20 files open");
        for (file, line) in [(19, 4500), (0, 15), (12, 2), (4, 2500), (18, 1700), (7, 2), (13, 3500), (16, 4000)] {
            if file == 7 || file == 16 {
                reverse_filter(&mut rt, file == 7);
                settle(&mut rt);
            }
            on_file(&mut rt, file, line);
            let d = rt.state.active();
            let (f, at) = d.cursor().unwrap();
            assert_eq!((f, at.line), (file, line));
            let row = d.row_of_line(f, at).unwrap() as usize;
            let expected = d.row_y(row) - d.scroll_offset();
            let drawn = cursor_on_screen(&rt) - rt.presented("diff/scroll").unwrap().0[1];
            assert!((expected - drawn).abs() <= 2.0, "file {file} line {line}: {expected} vs {drawn}");
        }
        rt.update(|s, tx| s.collapse_all_context(tx));
        assert_eq!(rt.state.text_usage(), 0);
        settle(&mut rt);
    }
    drop(rt);
    std::fs::remove_dir_all(dir).unwrap();
}
