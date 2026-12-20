use std::sync::Arc;
use std::time::Instant;

use rain_core::{Anchor, Disposition, Launch, RepoLaunch, Shared, Side};
use rain_diffview::{DiffMode, LineRange, LineRef, SpanSelection};
use rune::{Env, Key, KeyEvent, Mods, Runtime};

use super::*;
use crate::app::Subset;

#[test]
fn m_fixture_loads_into_the_tree_split_by_repo() {
    let rt = runtime(app(workspace("fixtures/m.patch"), true));
    let s = &rt.state;
    assert_eq!(s.phase, Phase::Ready);
    assert_eq!(s.tree.files.len(), 40);
    assert_eq!(s.diff.files().len(), 40);
    let ids: Vec<&str> = s.repos.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["app", "server"]);
    assert!(s.keys.iter().all(|k| k.starts_with("app/") || k.starts_with("server/")));
}

#[test]
fn a_loaded_diff_lands_at_once_without_animating_its_rows_in() {
    let mut a = App::new(
        Launch {
            session: "t".into(),
            fixture: Some(workspace("fixtures/m.patch")),
            ..Launch::default()
        },
        Arc::new(Shared::default()),
        None,
        None,
    );
    a.start_loading(Arc::new(|| {}));
    let mut rt = runtime(a);
    let t = Instant::now();
    while rt.state.phase != Phase::Ready && t.elapsed().as_secs() < 60 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.state.phase, Phase::Ready);
    let els = rt.elements();
    let lines = els
        .iter()
        .filter(|e| e.path.contains("/diff/scroll/rows/") && e.key.as_deref() == Some("text"));
    assert!(lines.count() > 20, "the first lines are mounted");
    let moving = els.iter().filter(|e| !e.exiting && e.moving).count();
    assert!(moving < 20, "{moving} elements still moving on the frame the diff arrived");
}

#[test]
fn bracket_moves_to_the_next_file() {
    let mut rt = runtime(app(workspace("fixtures/m.patch"), false));
    assert_eq!(rt.state.current(), Some(0));
    typed(&mut rt, "]");
    assert_eq!(rt.state.current(), Some(1));
    typed(&mut rt, "]");
    typed(&mut rt, "[");
    assert_eq!(rt.state.current(), Some(1));
}

#[test]
fn space_marks_viewed_and_lands_on_the_next_unviewed_in_reading_order() {
    let mut rt = runtime(app(story(), true));
    let first = rt.state.keys[0].clone();
    assert_eq!(
        first, "server/src/Api/VouchersController.cs",
        "reading order puts the critical file first"
    );
    rt.state.set_viewed(1, true);
    assert_eq!(rt.state.current(), Some(0));
    press(&mut rt, Key::Text(" ".into()), Mods::default());
    assert!(rt.state.is_viewed(0));
    assert_eq!(rt.state.current(), Some(2), "skips the viewed file");
    assert!(rt.state.tree.file(&first).unwrap().viewed);
    assert!(
        rt.state
            .shared
            .lock()
            .viewed
            .iter()
            .any(|v| v.file_path == "src/Api/VouchersController.cs" && v.repo == "server")
    );
}

#[test]
fn line_selection_and_c_open_the_composer_and_ctrl_enter_saves_a_range_thread() {
    let mut rt = runtime(app(story(), true));
    let f = &rt.state.diff.files()[0];
    let news: Vec<u32> = f.lines.iter().filter(|l| l.new != 0).map(|l| l.new).collect();
    let (a, b) = (news[3], news[5]);
    rt.update(|s, _| {
        s.active_mut().set_selection(Some(LineRange {
            file: 0,
            start: LineRef::new(Side::New, a),
            end: LineRef::new(Side::New, b),
        }))
    });
    settle(&mut rt);
    typed(&mut rt, "c");
    let anchor = Anchor::Range {
        side: Side::New,
        start: a,
        end: b,
    };
    assert_eq!(rt.state.composer.as_ref().map(|c| c.anchor), Some(anchor));
    assert!(rt.find("composer").is_some(), "the composer is drawn under the lines");
    let before = rt.state.shared.lock().version;
    typed(&mut rt, "Why?");
    assert_eq!(rt.state.composer_edit.text, "Why?");
    press(&mut rt, Key::Enter, ctrl());
    let s = rt.state.shared.lock();
    assert!(s.version > before);
    let t = s.threads.last().expect("a thread");
    assert_eq!(t.anchor, anchor);
    assert_eq!(t.messages[0].body, "Why?");
    assert_eq!((t.repo.as_str(), t.file_path.as_str()), ("server", "src/Api/VouchersController.cs"));
    assert!(t.code_snapshot.is_some());
    drop(s);
    assert!(rt.state.composer.is_none());
}

#[test]
fn a_text_span_and_c_give_a_span_anchor() {
    let mut rt = runtime(app(story(), true));
    let n = rt.state.diff.files()[0].lines.iter().find(|l| l.new != 0).unwrap().new;
    rt.update(|s, _| {
        s.active_mut().set_span_selection(Some(SpanSelection {
            file: 0,
            side: Side::New,
            start_line: n,
            start_col: 2,
            end_line: n,
            end_col: 6,
            text: "ing ".into(),
        }))
    });
    typed(&mut rt, "c");
    let c = rt.state.composer.clone().expect("composer");
    assert!(matches!(
        c.anchor,
        Anchor::Span {
            start_col: 2,
            end_col: 6,
            ..
        }
    ));
    assert_eq!(c.preview, "ing ");
    typed(&mut rt, "x");
    press(&mut rt, Key::Enter, ctrl());
    let s = rt.state.shared.lock();
    assert!(matches!(s.threads.last().unwrap().anchor, Anchor::Span { .. }));
}

#[test]
fn c_on_the_cursor_line_saves_a_line_thread_and_r_builds_a_reply_chain() {
    let mut rt = runtime(app(story(), true));
    let n = rt.state.diff.files()[0].lines.iter().find(|l| l.new != 0).unwrap().new;
    rt.update(|s, _| s.active_mut().set_cursor(Some((0, LineRef::new(Side::New, n)))));
    settle(&mut rt);
    typed(&mut rt, "c");
    typed(&mut rt, "Line note");
    press(&mut rt, Key::Enter, ctrl());
    let id = {
        let s = rt.state.shared.lock();
        let t = s.threads.last().expect("a thread");
        assert_eq!(t.anchor, Anchor::Line { side: Side::New, line: n });
        t.id.clone()
    };
    for body in ["first reply", "second reply"] {
        typed(&mut rt, "r");
        assert_eq!(rt.state.reply_to.as_deref(), Some(id.as_str()));
        typed(&mut rt, body);
        press(&mut rt, Key::Enter, ctrl());
        assert!(rt.state.reply_to.is_none(), "the reply box closes once sent");
    }
    let s = rt.state.shared.lock();
    let bodies: Vec<&str> = rain_comments::ops::thread(&s, &id)
        .unwrap()
        .messages
        .iter()
        .map(|m| m.body.as_str())
        .collect();
    assert_eq!(bodies, ["Line note", "first reply", "second reply"]);
}

#[test]
fn escape_closes_the_composer_and_keeps_a_draft() {
    let mut rt = runtime(app(story(), true));
    rt.update(|s, tx| {
        s.active_mut().set_cursor(Some((0, LineRef::new(Side::New, 20))));
        s.comment(tx);
    });
    settle(&mut rt);
    typed(&mut rt, "draft");
    press(&mut rt, Key::Escape, Mods::default());
    assert!(rt.state.composer.is_none());
    assert_eq!(rt.state.shared.lock().drafts.len(), 1);
    typed(&mut rt, "j");
    assert!(
        rt.state.active().cursor().is_some(),
        "keys reach the diff once the composer is gone"
    );
}

#[test]
fn a_on_a_focused_card_agrees_and_again_clears() {
    let mut a = app(story(), true);
    seed_threads(&mut a);
    let id = a.mirror.threads[0].id.clone();
    a.focused_thread = Some(id.clone());
    let mut rt = runtime(a);
    typed(&mut rt, "a");
    assert_eq!(
        rain_comments::ops::thread(&rt.state.shared.lock(), &id).unwrap().disposition,
        Some(Disposition::Agree)
    );
    assert_eq!(rt.state.waiting_count(), 1, "the agreed thread no longer waits");
    typed(&mut rt, "a");
    assert_eq!(rain_comments::ops::thread(&rt.state.shared.lock(), &id).unwrap().disposition, None);
    typed(&mut rt, "?");
    assert_eq!(
        rain_comments::ops::thread(&rt.state.shared.lock(), &id).unwrap().disposition,
        Some(Disposition::Ask)
    );
}

#[test]
fn shift_j_moves_to_the_next_list_sections_first_file() {
    use crate::app::board::section_of;
    let mut rt = runtime(app(story(), true));
    let order = rt.state.list_order();
    let first = section_of(rt.state.group_of(order[0]));
    let want = *order.iter().find(|&&g| section_of(rt.state.group_of(g)) != first).unwrap();
    typed(&mut rt, "J");
    assert_eq!(rt.state.current(), Some(want));
    assert!(!rt.state.section_folded(section_of(rt.state.group_of(want))), "the section opens");
    assert!(rt.state.subset().is_none(), "a section doesn't narrow the reader");
    typed(&mut rt, "K");
    assert_eq!(rt.state.current(), Some(order[0]));
}
#[test]
fn find_hits_are_those_of_a_search_over_lowered_text() {
    let mut rt = runtime(app(story(), true));
    for q in ["VoUcHeR", "e", "(", "s.c", "ee", "voucher service"] {
        rt.update(|s, _| {
            s.find.edit.text = q.into();
            s.run_find();
        });
        let mut want = Vec::new();
        for (fi, f) in rt.state.active().files().iter().enumerate() {
            let text = f.text.to_ascii_lowercase();
            let mut last = u32::MAX;
            for (at, _) in text.match_indices(q.to_ascii_lowercase().as_str()) {
                let i = f.lines.partition_point(|r| (r.end as usize) < at) as u32;
                if (i as usize) < f.lines.len() && i != last && f.lines[i as usize].start as usize <= at {
                    last = i;
                    want.push((fi, i));
                }
            }
        }
        want.truncate(10_000);
        assert_eq!(rt.state.find.hits, want, "{q}");
    }
}

#[test]
fn find_hits_follow_the_diff_on_screen() {
    let mut rt = runtime(app(story(), true));
    typed(&mut rt, "/");
    typed(&mut rt, "voucher");
    assert!(!rt.state.find.hits.is_empty());
    press(&mut rt, Key::Escape, Mods::default());
    rt.update(|s, _| {
        s.apply_filter(&rain_tree::TreeFilter {
            repos: [0].into(),
            ..Default::default()
        })
    });
    settle(&mut rt);
    assert!(rt.state.filter.subset.is_some());
    typed(&mut rt, "/");
    press(&mut rt, Key::Enter, Mods::default());
    let files = rt.state.active().files().to_vec();
    for &(f, i) in &rt.state.find.hits {
        let line = files
            .get(f)
            .filter(|x| (i as usize) < x.lines.len())
            .map(|x| x.line_text(i).to_ascii_lowercase());
        assert!(line.is_some_and(|l| l.contains("voucher")), "stale hit ({f}, {i})");
    }
}

#[test]
fn a_pushed_overview_refreshes_the_chapters() {
    let mut rt = runtime(app(story(), true));
    {
        let mut s = rt.state.shared.lock();
        let doc = s.overview.as_mut().expect("the story has an overview");
        doc.graph.walkthrough.as_mut().expect("the story has a walkthrough").steps.reverse();
        s.overview_version += 1;
        s.version += 1;
    }
    rt.state.shared.notify();
    settle(&mut rt);
    let doc = rt.state.overview.as_ref().unwrap().document.clone();
    let want = rain_overview::chapters(&doc, &rt.state.keys, &rt.state.tags);
    let titles = |c: &rain_overview::Chapters| c.chapters.iter().map(|x| x.title.clone()).collect::<Vec<_>>();
    assert_eq!(titles(&rt.state.chapters), titles(&want));
}
#[test]
fn a_session_change_keeps_the_overview_it_did_not_touch() {
    let mut a = app(story(), true);
    let before = a.mirror.overview.clone();
    assert!(before.is_some());
    a.mutate(|s| rain_comments::ops::set_viewed(s, "", "x.cs", "h"));
    assert_eq!(a.mirror.overview, before);
    assert_eq!(a.mirror.overview, a.shared.lock().overview, "the session keeps its own");
    assert!(a.mirror.viewed.iter().any(|v| v.file_path == "x.cs"), "the rest is fresh");
}

#[test]
fn palette_runs_a_command_by_name() {
    let mut rt = sized_runtime(app(story(), true), (1920.0, 1080.0));
    assert_eq!(rt.state.settings.layout, ViewLayout::Split, "split is the default");
    assert_eq!(rt.state.diff.mode(), DiffMode::Split, "1920 pt leaves room to split");
    press(&mut rt, Key::Command('k'), ctrl());
    assert!(rt.state.palette.open);
    assert!(rt.find("palette").is_some());
    typed(&mut rt, "split");
    assert_eq!(rt.state.palette.edit.text, "split");
    press(&mut rt, Key::Enter, Mods::default());
    assert!(!rt.state.palette.open);
    assert_eq!(rt.state.settings.layout, ViewLayout::Unified);
    assert_eq!(rt.state.diff.mode(), DiffMode::Unified);
}

#[test]
fn narrow_windows_read_split_as_unified() {
    let mut a = app(story(), true);
    a.settings.layout = ViewLayout::Split;
    let mut rt = runtime(a);
    rt.state.set_diff_width(1000.0);
    assert_eq!(rt.state.diff.mode(), DiffMode::Unified);
    rt.state.set_diff_width(1700.0);
    assert_eq!(rt.state.diff.mode(), DiffMode::Split);
}

#[test]
fn m_opens_the_map_overlay_and_a_node_press_jumps_to_its_file() {
    let mut a = app(story(), true);
    let nodes = &mut a.overview.as_mut().unwrap().document.graph.nodes;
    let service = nodes.iter_mut().find(|n| n.id == "voucher-service").unwrap();
    service.files[0].revision = Some(rain_core::overview::GraphRevision::Base);
    service.files[0].start_line = Some(26);
    let mut rt = runtime(a);
    rt.update(|s, _| s.menus.more = true);
    settle(&mut rt);
    let map = rt
        .elements()
        .into_iter()
        .any(|e| !e.exiting && e.role == "menuitem" && e.label.as_deref() == Some("Map"));
    assert!(map, "the ⋯ menu offers the Map");
    rt.update(|s, _| {
        s.menus.close();
    });
    settle(&mut rt);
    typed(&mut rt, "m");
    assert!(rt.state.layout.is_open(Overlay::Map));
    assert!(rt.find("overlay-map").is_some());
    assert!(rt.find("main").is_some(), "the reader stays under the overlay");
    press(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.layout.is_open(Overlay::Map));
    typed(&mut rt, "m");
    for _ in 0..2 {
        rt.update(|s, tx| s.diagram_event(rain_diagram::DiagramEvent::Node("voucher-service".into()), tx));
    }
    settle(&mut rt);
    assert!(!rt.state.layout.is_open(Overlay::Map));
    assert_eq!(rt.state.current_key().as_deref(), Some("server/src/Services/VoucherService.cs"));
    assert_eq!(rt.state.active().cursor().unwrap().1, LineRef::new(Side::Old, 26));
}
#[test]
fn threads_imported_elsewhere_show_up_without_losing_the_place() {
    let mut rt = runtime(app(story(), true));
    typed(&mut rt, "]");
    let at = rt.state.current();
    {
        let mut s = rt.state.shared.lock();
        rain_comments::ops::add_thread(
            &mut s,
            "server",
            "src/Data/Voucher.cs",
            Anchor::Line { side: Side::New, line: 9 },
            "From HTTP",
            Some("claude"),
            None,
        );
    }
    settle(&mut rt);
    assert_eq!(rt.state.mirror.threads.len(), 1);
    assert_eq!(rt.state.diff.annotations().iter().filter(|a| !a.id.starts_with("note:")).count(), 1);
    assert_eq!(rt.state.current(), at);
    assert_eq!(rt.state.waiting_count(), 1);
}

#[test]
fn find_jumps_between_matches() {
    let mut rt = runtime(app(story(), true));
    typed(&mut rt, "/");
    assert!(rt.state.find.open);
    typed(&mut rt, "recordvoucher");
    assert!(rt.state.find.hits.len() >= 2, "{:?}", rt.state.find.hits);
    press(&mut rt, Key::Enter, Mods::default());
    assert!(rt.state.active().cursor().is_some());
    press(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.find.open);
}

#[test]
fn session_survives_a_restart() {
    let dir = temp_dir();
    let launch = Launch {
        session: "restart".into(),
        fixture: Some(story()),
        overview: Some(overview()),
        ..Launch::default()
    };
    {
        let mut a = App::new(launch.clone(), Arc::new(Shared::default()), Some(dir.clone()), None);
        a.load_now();
        a.set_viewed(0, true);
        seed_threads(&mut a);
        a.autosave.take();
    }
    let mut b = App::new(launch, Arc::new(Shared::default()), Some(dir), None);
    b.load_now();
    assert!(b.is_viewed(0));
    assert_eq!(b.mirror.threads.len(), 2);
    assert_eq!(b.mirror.threads[0].messages.len(), 3);
}

#[test]
fn a_read_only_window_never_saves_and_says_so() {
    let dir = temp_dir();
    let launch = Launch {
        session: "held".into(),
        fixture: Some(story()),
        read_only: true,
        ..Launch::default()
    };
    let mut a = App::new(launch.clone(), Arc::new(Shared::default()), Some(dir.clone()), None);
    a.load_now();
    assert!(a.autosave.is_none());
    assert!(a.status.contains("won't be saved"), "{}", a.status);
    a.set_viewed(0, true);
    seed_threads(&mut a);
    drop(a);
    let file = rain_comments::SessionFile::path_in(&dir, "held");
    assert!(!file.exists());
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&file, b"unfinished hand edit").unwrap();
    let b = App::new(launch, Arc::new(Shared::default()), Some(dir), None);
    drop(b);
    assert_eq!(std::fs::read(&file).unwrap(), b"unfinished hand edit");
    assert!(
        !file.with_extension("json.corrupt").exists(),
        "only the owner may recover a session"
    );
}

#[test]
fn a_window_made_read_only_by_its_lock_says_why() {
    let launch = Launch {
        session: "unlocked".into(),
        fixture: Some(story()),
        read_only: true,
        read_only_reason: Some("The session lock could not be taken (Access is denied.)".into()),
        ..Launch::default()
    };
    let a = App::new(launch, Arc::new(Shared::default()), Some(temp_dir()), None);
    assert!(a.autosave.is_none());
    assert_eq!(
        a.status,
        "The session lock could not be taken (Access is denied.): changes here won't be saved"
    );
}

#[test]
fn a_session_file_that_cannot_be_read_is_never_autosaved_over() {
    let dir = temp_dir();
    let file = rain_comments::SessionFile::path_in(&dir, "locked");
    std::fs::create_dir_all(&file).unwrap();
    let launch = Launch {
        session: "locked".into(),
        fixture: Some(story()),
        ..Launch::default()
    };
    let mut a = App::new(launch, Arc::new(Shared::default()), Some(dir), None);
    a.load_now();
    assert!(a.autosave.is_none(), "nothing may write over what could not be read");
    assert!(a.status.contains("not saved"), "{}", a.status);
    assert!(
        file.is_dir() && !file.with_extension("json.corrupt").exists(),
        "an IO error is not corruption"
    );
}

#[test]
fn a_failed_reload_keeps_the_reader_and_says_why() {
    let mut a = app(story(), true);
    let files = a.keys.len();
    a.launch.fixture = Some(temp_dir().join("gone.patch"));
    a.reload();
    assert_eq!(a.phase, Phase::Ready, "the working reader stays");
    assert_eq!(a.keys.len(), files);
    assert!(a.status.starts_with("Reload failed"), "{}", a.status);
    assert!(a.reloader.toast.as_ref().is_some_and(|(m, _)| m.starts_with("Reload failed")));
}

#[test]
fn an_unreadable_session_file_is_kept_aside_not_overwritten() {
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let file = rain_comments::SessionFile::path_in(&dir, "corrupt");
    std::fs::write(&file, b"{\"threads\": [").unwrap();
    let launch = Launch {
        session: "corrupt".into(),
        fixture: Some(story()),
        ..Launch::default()
    };
    let mut a = App::new(launch, Arc::new(Shared::default()), Some(dir), None);
    a.load_now();
    a.autosave.take();
    assert_eq!(
        std::fs::read(file.with_extension("json.corrupt")).unwrap(),
        b"{\"threads\": [",
        "the unreadable file is kept"
    );
}

#[test]
fn an_unreadable_session_file_opens_the_save_before_it_and_says_so() {
    use rain_comments::SessionFile;

    let dir = temp_dir();
    let file = SessionFile::path_in(&dir, "backed");
    let mut saved = rain_core::Session::default();
    let at = Anchor::Line { side: Side::New, line: 1 };
    rain_comments::ops::add_thread(&mut saved, "", "a.cs", at, "kept", None, None);
    SessionFile::save(&file, &saved).unwrap();
    SessionFile::save(&file, &saved).unwrap();
    std::fs::write(&file, b"{\"threads\": [").unwrap();
    let launch = Launch {
        session: "backed".into(),
        fixture: Some(story()),
        ..Launch::default()
    };
    let shared = Arc::new(Shared::default());
    let mut a = App::new(launch.clone(), shared.clone(), Some(dir.clone()), None);
    assert_eq!(shared.lock().threads.len(), 1, "the review comes back from the backup");
    assert_eq!(
        a.status,
        "backed.json was unreadable: opened the save before it; the unreadable file is kept as backed.json.corrupt"
    );
    a.load_now();
    assert!(a.status.contains("opened the save before it"), "{}", a.status);
    a.autosave.take();
    assert_eq!(std::fs::read(file.with_extension("json.corrupt")).unwrap(), b"{\"threads\": [");
    assert_eq!(SessionFile::load(&file).unwrap().threads.len(), 1, "saved back under its own name");
    assert!(SessionFile::load_backup(&file).is_some(), "the backup is still there");

    std::fs::write(&file, b"again").unwrap();
    std::fs::write(SessionFile::backup_path(&file), b"both").unwrap();
    let shared = Arc::new(Shared::default());
    let mut b = App::new(launch, shared.clone(), Some(dir.clone()), None);
    b.load_now();
    b.autosave.take();
    assert!(shared.lock().threads.is_empty(), "no readable copy: an empty session, as before");
    assert!(!b.status.contains("opened the save"), "{}", b.status);
    let aside = std::fs::read_dir(&dir)
        .unwrap()
        .filter(|e| e.as_ref().unwrap().path().extension().is_some_and(|x| x == "corrupt"))
        .count();
    assert_eq!(aside, 2, "the second unreadable file was moved aside too");
}

#[test]
fn a_second_unreadable_session_file_does_not_replace_the_first_backup() {
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let file = rain_comments::SessionFile::path_in(&dir, "twice");
    std::fs::write(file.with_extension("json.corrupt"), b"first").unwrap();
    std::fs::write(&file, b"second").unwrap();
    let launch = Launch {
        session: "twice".into(),
        fixture: Some(story()),
        ..Launch::default()
    };
    let mut a = App::new(launch, Arc::new(Shared::default()), Some(dir.clone()), None);
    a.load_now();
    a.autosave.take();
    assert_eq!(std::fs::read(file.with_extension("json.corrupt")).unwrap(), b"first");
    let backups: Vec<Vec<u8>> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "corrupt"))
        .map(|e| std::fs::read(e.path()).unwrap())
        .collect();
    assert!(backups.contains(&b"second".to_vec()), "the newer one is kept beside it");
}

#[test]
fn a_broken_settings_file_is_reported_and_not_saved_over() {
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    std::fs::write(&path, b"{\"editor\": \"rider\",}").unwrap();
    let mut a = App::new(Launch::default(), Arc::new(Shared::default()), None, Some(path.clone()));
    assert!(a.status.starts_with("settings ignored"), "{}", a.status);
    a.save_settings();
    assert_eq!(std::fs::read(&path).unwrap(), b"{\"editor\": \"rider\",}");
}

#[test]
fn a_failed_settings_save_is_shown_in_the_status_line() {
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut a = App::new(Launch::default(), Arc::new(Shared::default()), None, Some(path.clone()));
    std::fs::create_dir_all(&path).unwrap();
    a.settings.theme = crate::settings::Theme::Dark;
    a.save_settings();
    assert!(a.status.starts_with("settings not saved"), "{}", a.status);
}

#[test]
fn a_failed_settings_save_is_not_hidden_by_the_change_that_caused_it() {
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut a = App::new(Launch::default(), Arc::new(Shared::default()), None, Some(path.clone()));
    std::fs::create_dir_all(&path).unwrap();
    a.set_layout(ViewLayout::Unified);
    assert!(a.status.starts_with("settings not saved"), "{}", a.status);
    a.set_profile(a.settings.keymap.profile);
    assert!(a.status.starts_with("settings not saved"), "{}", a.status);
    a.status.clear();
    a.save_shortcuts();
    assert!(a.status.starts_with("settings not saved"), "{}", a.status);
}

#[test]
fn a_folder_that_is_not_a_repo_is_an_error_not_an_empty_diff() {
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let a = app_with(Launch {
        session: "err".into(),
        repos: vec![RepoLaunch {
            dir: dir.clone(),
            ..RepoLaunch::default()
        }],
        ..Launch::default()
    });
    match &a.phase {
        Phase::Error(msg) => assert!(msg.contains("not a git repository"), "{msg}"),
        p => panic!("expected an error, got {p:?}"),
    }
    let rt = runtime(a);
    assert!(rt.find("error").is_some());
}

#[test]
fn the_load_error_reloads_from_its_button() {
    let mut a = app(story(), false);
    a.phase = Phase::Error("fatal: bad revision".into());
    let mut rt = runtime(a);
    let (x, y) = rt.find("error-reload").expect("a Reload button beside the error");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(rt.state.phase, Phase::Ready, "the reload loaded the diff");
}

#[test]
fn launch_flags_parse_from_leftover_arguments() {
    let args: Vec<String> = [
        "--fixture",
        "a.patch",
        "--overview",
        "o.json",
        "--repo",
        "x",
        "--repo",
        "y",
        "--base",
        "main",
        "--merge-base",
        "-w",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let l = launch_from_args(&args);
    assert_eq!(l.fixture, Some("a.patch".into()));
    assert_eq!(l.repos.len(), 2);
    assert!(l.repos.iter().all(|r| r.base == "main" && r.merge_base));
    assert!(l.ignore_whitespace);
}

/// Release-only: `cargo test -p rain-app --release -- --ignored --nocapture`. Needs
/// `cargo xtask fixtures --tier xl`.
#[test]
#[ignore]
fn xl_launch_to_first_frame() {
    let xl = std::env::var_os("RAIN_XL_PATCH").map_or_else(|| workspace("fixtures/gen/xl/diff.patch"), PathBuf::from);
    assert!(xl.exists(), "run cargo xtask fixtures --tier xl first ({})", xl.display());
    let launch = Launch {
        session: "xl".into(),
        fixture: Some(xl),
        clean: true,
        ..Launch::default()
    };
    let t0 = Instant::now();
    let dir = temp_dir();
    let mut a = App::new(launch.clone(), Arc::new(Shared::default()), Some(dir), None);
    a.settings.layout = ViewLayout::Unified;
    let data = load::load(&launch, &a.shared, &|_| {}).expect("xl loads");
    let lines: u64 = data.files.iter().map(|f| f.lines.len() as u64).sum();
    let load_ms = ms(t0);
    let t1 = Instant::now();
    a.install(data);
    let install_ms = ms(t1);
    let mut rt = Runtime::new(a, view, (1920.0, 1080.0), Env::new(true, 1.0));
    rt.on_key = Some(on_key);
    rt.poll = Some(|s: &mut App, _, tx| s.poll(tx));
    rt.frame(0.0);
    let data_to_frame = ms(t1);
    let launch_to_frame = ms(t0);
    let t2 = Instant::now();
    rt.state.settings.layout = ViewLayout::Split;
    rt.state.apply_split();
    rt.frame(1.0 / 60.0);
    let split_ms = ms(t2);
    let t3 = Instant::now();
    let last = rt.state.keys.len() - 1;
    rt.update(|s, tx| s.goto_file(last, tx));
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
    let jump_ms = ms(t3);
    let space = |rt: &mut Runtime<App>| {
        let file = rt.state.current().unwrap();
        let start = Instant::now();
        rt.key(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
        let elapsed = ms(start);
        assert!(rt.state.is_viewed(file) && rt.state.diff.collapsed(file));
        assert_ne!(rt.state.current(), Some(file));
        elapsed
    };
    let space_ms = space(&mut rt);
    let landed = rt.state.current().unwrap_or(0);
    println!(
        "Space landed on {} ({} lines, collapsed {}), rows {}",
        rt.state.keys[landed],
        rt.state.diff.files()[landed].lines.len(),
        rt.state.diff.collapsed(landed),
        rt.state.diff.row_count()
    );
    println!(
        "XL {} files, {lines} lines: load (parse+tags+hash) {load_ms:.0} ms, install {install_ms:.0} ms, data→first frame {data_to_frame:.0} ms, \
         launch→first frame {launch_to_frame:.0} ms, split switch {split_ms:.0} ms, jump to last file {jump_ms:.0} ms, Space {space_ms:.0} ms, collapsed {}",
        rt.state.keys.len(),
        (0..rt.state.keys.len()).filter(|&i| rt.state.diff.collapsed(i)).count()
    );
    assert!(data_to_frame < 2_000.0);

    let mut samples = [space_ms; 64];
    for sample in &mut samples[1..] {
        rt.frame(1.0 / 60.0);
        *sample = space(&mut rt);
    }
    samples.sort_unstable_by(f64::total_cmp);
    println!(
        "XL Space over 64 presses, median {:.2} ms, p95 {:.2} ms, max {:.2} ms",
        (samples[31] + samples[32]) / 2.0,
        samples[60],
        samples[63]
    );
}

#[test]
fn whitespace_only_files_are_tagged_with_or_without_w() {
    let dir = scratch_repo();
    for w in [false, true] {
        let a = repo_app(&dir, Arc::new(Shared::default()), w);
        let key = a.keys.iter().find(|k| k.ends_with("ws.cs")).expect("ws.cs stays listed").clone();
        assert_eq!(a.tags[&key], rain_core::FileTag::FormattingOnly, "-w {w}");
        let code = a.keys.iter().find(|k| k.ends_with("a.cs")).unwrap();
        assert_eq!(a.tags[code], rain_core::FileTag::Review);
    }
}

#[test]
fn unchanged_ranges_open_once_the_whole_file_is_read() {
    let dir = scratch_repo();
    let mut a = repo_app(&dir, Arc::new(Shared::default()), false);
    let f = a.keys.iter().position(|k| k.ends_with("a.cs")).unwrap();
    assert!(!a.diff.expandable(f));
    let hidden = a.diff.hidden(f, 0).unwrap();
    assert!(hidden > 30);
    a.diff.request_expand(f, 0, rain_diffview::Expand::All);
    a.fetch_texts(f);
    assert!(a.diff.expandable(f));
    assert_eq!(a.diff.hidden(f, 0), Some(0));
}

#[test]
fn a_thread_outside_the_diff_sits_on_its_line_while_its_context_is_open() {
    let dir = scratch_repo();
    let shared = Arc::new(Shared::default());
    let mut a = repo_app(&dir, shared.clone(), false);
    let f = a.keys.iter().position(|k| k.ends_with("a.cs")).unwrap();
    let files = a.diff.files().to_vec();
    let excerpt = move |_: &str, p: &str, an: &Anchor| {
        files
            .iter()
            .find(|f| f.path == p)
            .and_then(|f| rain_comments::ops::snapshot_at(f, an, p))
    };
    let json = r#"{"type":"thread","filePath":"a.cs","position":{"side":"new","line":10},"body":"why ten?","author":"claude"}"#;
    let r = a.mutate(|s| rain_comments::apply_with_excerpts(s, rain_comments::from_difit_json(json).unwrap(), "", &excerpt));
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    a.rebuild_annotations();
    let id = a.mirror.threads[0].id.clone();
    let at = LineRef::new(Side::New, 10);
    let in_strip = |a: &App| a.strip_threads(f).iter().any(|t| t.id == id);
    let inline = |a: &App| a.diff.row_of_line(f, at).is_some() && a.diff.annotations().iter().any(|x| x.id == id);
    assert!(a.unplaced[&f].contains(&id));
    assert!(in_strip(&a) && !inline(&a), "folded away, it waits in the strip");

    a.diff.request_expand(f, 0, rain_diffview::Expand::All);
    a.fetch_texts(f);
    assert!(inline(&a) && !in_strip(&a), "expanded, it sits on line 10");
    a.diff.collapse_expanded(f);
    assert!(in_strip(&a) && !inline(&a), "collapsed, it goes back to the strip");

    let mut tx = rune::Tx::default();
    a.toggle_whole(f, &mut tx);
    assert!(inline(&a) && !in_strip(&a), "whole file shows it on its line");
    a.toggle_whole(f, &mut tx);
    assert!(in_strip(&a));

    a.toggle_fold(&id);
    a.show_off_diff(&id, &mut tx);
    assert!(!a.is_folded(&id) && inline(&a), "a strip badge opens its line");

    a.open_composer(f, Anchor::Line { side: Side::New, line: 12 }, String::new(), None, &mut tx);
    a.submit_composer("and twelve?".into());
    let mine = a
        .mirror
        .threads
        .iter()
        .find(|t| t.messages[0].body == "and twelve?")
        .unwrap()
        .id
        .clone();
    assert!(
        !a.strip_threads(f).iter().any(|t| t.id == mine),
        "a comment on an opened line stays there"
    );

    let back: serde_json::Value = serde_json::from_str(&rain_comments::comments_json_string(&shared.lock(), None)).unwrap();
    let t = back["threads"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == id.as_str())
        .unwrap()
        .clone();
    assert_eq!(t["position"]["line"], 10);
    assert!(t.get("target").is_none(), "a line thread, not a file-level one");
}

#[test]
fn a_thread_follows_its_line_when_a_commit_moves_it() {
    let dir = scratch_repo();
    let shared = Arc::new(Shared::default());
    rain_comments::ops::add_thread(
        &mut shared.lock(),
        "",
        "a.cs",
        Anchor::Line { side: Side::New, line: 40 },
        "why forty?",
        Some("claude"),
        None,
    );
    let a = repo_app(&dir, shared.clone(), false);
    assert_eq!(shared.lock().threads[0].code_snapshot.as_ref().unwrap().content, "int forty;");
    drop(a);
    let lines: String = format!(
        "// one\n// two\n{}",
        numbered(80, |i| if i == 40 { "int forty;".into() } else { format!("int a{i};") })
    );
    std::fs::write(dir.join("a.cs"), lines).unwrap();
    git(&dir, &["commit", "-q", "-am", "three"]);
    let a = repo_app_from(&dir, "HEAD~2", shared.clone(), false);
    let t = shared.lock().threads[0].clone();
    assert_eq!(t.anchor, Anchor::Line { side: Side::New, line: 42 });
    assert_eq!(t.original, Some(Anchor::Line { side: Side::New, line: 40 }));
    assert!(!t.outdated);
    assert!(a.unplaced.is_empty(), "{:?}", a.unplaced);
}

#[test]
fn escape_with_nothing_open_reaches_the_diff() {
    let mut rt = runtime(app(story(), true));
    let n = rt.state.diff.files()[0].lines.iter().find(|l| l.new != 0).unwrap().new;
    rt.update(|s, _| s.active_mut().set_cursor(Some((0, LineRef::new(Side::New, n)))));
    settle(&mut rt);
    assert!(rt.state.active().cursor().is_some());
    press(&mut rt, Key::Escape, Mods::default());
    assert!(rt.state.active().cursor().is_none(), "the diff took the Escape");
}

#[test]
fn a_subset_routes_active_global_and_local() {
    let mut rt = runtime(app(workspace("fixtures/m.patch"), false));
    rt.update(|s, _| {
        let sub = Subset::new(s, vec![5, 2], None);
        s.filter.subset = Some(sub);
    });
    settle(&mut rt);
    let s = &rt.state;
    assert_eq!(s.active().files().len(), 2);
    assert!(Arc::ptr_eq(&s.active().files()[0], &s.diff.files()[5]), "shares the file, no copy");
    assert_eq!((s.global(0), s.global(1), s.global(2)), (5, 2, usize::MAX));
    assert_eq!((s.local(2), s.local(5), s.local(0)), (Some(1), Some(0), None));
    assert_eq!(s.current(), Some(5));
    assert_eq!(s.active().mode(), s.diff.mode());
    let bar = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("filter-bar-text"));
    assert_eq!(bar.and_then(|e| e.text).as_deref(), Some("2 of 40 files"), "no dash without terms");
    typed(&mut rt, "]");
    assert_eq!(rt.state.current(), Some(2));
    typed(&mut rt, "]");
    assert_eq!(rt.state.current(), Some(2), "] stays inside the subset");
    rt.update(|s, _| s.filter.subset = None);
    settle(&mut rt);
    assert_eq!(rt.state.active().files().len(), 40);
}

#[test]
fn a_palette_chapter_jumps_to_its_first_file() {
    let mut rt = runtime(app(story(), true));
    let last = rt.state.chapters.chapters.len() - 1;
    let title = rt.state.chapters.chapters[last].title.clone();
    palette_pick(&mut rt, &format!("chapter {}: {title}", last + 1));
    assert_eq!(rt.state.chapter, last);
    assert_eq!(rt.state.current(), rt.state.chapter_files(last).first().copied());
}

fn scene_runtime(a: App, size: (f32, f32)) -> Runtime<App> {
    let mut rt = Runtime::new(
        a,
        view,
        size,
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    rt.on_key = Some(on_key);
    rt.poll = Some(|s: &mut App, _, tx| s.poll(tx));
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

#[test]
fn every_scene_loads_and_draws_at_both_sizes_in_both_themes_without_an_inspector() {
    let names: Vec<&str> = crate::spec().scenes.iter().map(|(n, _)| *n).collect();
    for want in [
        "files",
        "split",
        "composer",
        "palette",
        "ruler",
        "filter",
        "wholefile",
        "notes",
        "error",
        "zoomed",
    ] {
        assert!(names.contains(&want), "scene {want} in {names:?}");
    }
    for gone in ["chapters", "queue", "comments", "inspector", "diagram"] {
        assert!(!names.contains(&gone), "scene {gone} is gone");
    }
    for (name, setup) in crate::spec().scenes {
        for size in [(1366.0, 768.0), (1920.0, 1080.0)] {
            for dark in [true, false] {
                let mut a = app(story(), true);
                setup(&mut a);
                assert!(a.settings_path.is_none() && a.autosave.is_none(), "{name} writes nothing");
                let mut rt = Runtime::new(a, view, size, Env::new(dark, 1.0));
                rt.on_key = Some(on_key);
                rt.poll = Some(|s: &mut App, _, tx| s.poll(tx));
                rt.frame(0.0);
                settle(&mut rt);
                assert!(rt.find("app").is_some(), "{name} draws at {size:?} dark {dark}");
                let insp = rt
                    .elements()
                    .iter()
                    .any(|e| e.key.as_deref().is_some_and(|k| k.starts_with("insp") || k == "inspector"));
                assert!(!insp, "{name} has no inspector element");
            }
        }
    }
}
#[test]
fn round_two_scenes_seed_what_they_show() {
    let mut a = app(story(), true);
    a.settings.theme = Theme::Light;
    a.settings.list_open = false;
    shell_scene("ruler")(&mut a);
    assert_eq!(a.settings.theme, Theme::System, "--theme decides, not saved settings");
    assert!(a.sidebar.is_open());
    assert_eq!(a.mirror.notes.len(), 3);
    assert_eq!(a.mirror.threads.len(), 2);
    assert!(!a.find.hits.is_empty());
    let mut rt = scene_runtime(a, (1920.0, 1080.0));
    rt.update(|s, _| s.set_reader_tab(crate::app::ReaderTab::Overview));
    settle(&mut rt);
    assert!(rt.find("story-notes").is_some(), "the story note is on the Overview tab");

    let mut a = app(story(), true);
    shell_scene("filter")(&mut a);
    let sub = a.filter.subset.as_ref().expect("a filter subset");
    assert!(!sub.files.is_empty() && sub.files.len() < a.keys.len());
    let rt = scene_runtime(a, (1920.0, 1080.0));
    assert!(rt.find("filter-bar").is_some());

    let repo = scratch_repo();
    let mut a = repo_app(&repo, Arc::new(Shared::default()), false);
    shell_scene("wholefile")(&mut a);
    let g = a.keys.iter().position(|k| k.ends_with("a.cs")).unwrap();
    assert!(a.diff.whole(g));
    let rt = scene_runtime(a, (1920.0, 1080.0));
    assert_eq!(rt.state.active().files()[g].path, "a.cs");
    assert!(rt.state.diff.whole(g));
}

fn palette_pick(rt: &mut Runtime<App>, query: &str) {
    press(rt, Key::Command('k'), ctrl());
    typed(rt, query);
    press(rt, Key::Enter, Mods::default());
    assert!(!rt.state.palette.open);
}

#[test]
fn palette_filter_items_count_and_toggle_the_filter() {
    let mut rt = runtime(app(story(), true));
    let rows = crate::palette::filtered(&rt.state, "filter:");
    let server = rows.iter().find(|e| e.label == "Filter: server").expect("a repo item");
    let n = rt.state.keys.iter().filter(|k| k.starts_with("server/")).count();
    assert_eq!(server.hint, format!("{n} files"));
    assert!(rows.iter().any(|e| e.label == "Filter: Must review"), "{rows:?}");
    for t in rain_core::FileTag::ALL {
        let listed = rows.iter().any(|e| e.label == format!("Filter: {}", t.label()));
        assert_eq!(listed, rt.state.tree.tag_count(t) > 0, "{t:?}: only tags with files");
    }

    palette_pick(&mut rt, "filter: server");
    assert_eq!(rt.state.tree.filter.repos.len(), 1);
    assert_eq!(rt.state.active().files().len(), n);
    assert!(rt.find("filter-bar").is_some());
    let on = crate::palette::filtered(&rt.state, "filter: server");
    assert!(on[0].hint.starts_with("on · "), "{:?}", on[0]);

    palette_pick(&mut rt, "filter: must review");
    assert_eq!(rt.state.tree.filter.tags.len(), 1, "repo and tag combine");
    assert!(!rt.state.active().files().is_empty());
    for l in 0..rt.state.active().files().len() {
        let g = rt.state.global(l);
        assert!(rt.state.keys[g].starts_with("server/"));
        assert_eq!(rt.state.tags.get(&rt.state.keys[g]), Some(&rain_core::FileTag::MustReview));
    }

    palette_pick(&mut rt, "clear file filter");
    assert!(rt.state.filter.subset.is_none());
    assert!(rt.find("filter-bar").is_none());
}

#[test]
fn palette_note_items_jump_to_their_place() {
    let mut a = app(story(), true);
    crate::seed_notes(&mut a);
    let mut rt = runtime(a);
    let notes = crate::palette::filtered(&rt.state, "note:");
    assert!(notes.iter().filter(|e| e.kind == "Note").count() >= 3, "{notes:?}");
    let line = rt
        .state
        .mirror
        .notes
        .iter()
        .find(|n| n.kind == rain_core::NoteKind::Line)
        .unwrap()
        .clone();
    let at = line.anchor.unwrap().lines().0;

    palette_pick(&mut rt, "note: amounts are kept");
    let (l, cursor) = rt.state.active().cursor().expect("cursor on the note's line");
    assert_eq!(rt.state.keys[rt.state.global(l)], line.key());
    assert_eq!(cursor.line, at);

    assert_eq!(rt.state.reader_tab(), crate::app::ReaderTab::Changes);
    assert!(rt.find("story-notes").is_none(), "the story is on the Overview tab");
    palette_pick(&mut rt, "note: what this change");
    assert_eq!(
        rt.state.reader_tab(),
        crate::app::ReaderTab::Overview,
        "a story note opens the Overview"
    );
    assert_eq!(rt.state.status, "Story note: on the Overview tab");
    assert!(rt.find("story-notes").is_some());
}

#[test]
fn the_status_bar_says_when_split_is_too_narrow() {
    let shows = |rt: &Runtime<App>, t: &str| rt.elements().iter().any(|e| !e.exiting && e.text.as_deref() == Some(t));
    let wide = sized_runtime(app(story(), true), (1920.0, 1080.0));
    assert!(wide.find("status-layout").is_some());
    assert!(shows(&wide, "Split") && !shows(&wide, "Split · narrow"));
    let narrow = scene_runtime(app(story(), false), (1366.0, 768.0));
    assert!(crate::app::layout::columns_per_side(narrow.state.diff_width) < crate::app::layout::SPLIT_MIN_COLUMNS);
    assert_eq!(narrow.state.diff.mode(), DiffMode::Unified);
    assert!(shows(&narrow, "Split · narrow"));
    let why = narrow.state.layout_reason().unwrap();
    let layout = narrow
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("status-layout"))
        .unwrap();
    assert_eq!(layout.label.as_deref(), Some(why.as_str()), "the reason rides on the control");
}
#[test]
fn a_filter_that_matches_nothing_says_so() {
    let mut rt = runtime(app(story(), true));
    rt.update(|s, _| {
        let f = rain_tree::TreeFilter {
            text: "no-such-file-anywhere".into(),
            ..Default::default()
        };
        s.apply_filter(&f);
    });
    settle(&mut rt);
    assert!(rt.state.active().files().is_empty());
    assert!(rt.find("filter-bar").is_some());
}

#[test]
fn a_session_change_refreshes_a_stale_filter_subset() {
    let mut rt = runtime(app(story(), true));
    rt.update(|s, _| {
        let f = rain_tree::TreeFilter {
            commented_only: true,
            ..Default::default()
        };
        s.apply_filter(&f);
    });
    settle(&mut rt);
    assert!(rt.state.active().files().is_empty(), "no comments yet");
    rt.update(|s, _| crate::seed_threads(s));
    settle(&mut rt);
    assert_eq!(rt.state.active().files().len(), 1, "the commented file joins the subset");
}

#[test]
fn the_close_hook_marks_a_close_request() {
    use std::sync::atomic::Ordering;
    let mut rt = runtime(app(story(), false));
    assert!(!crate::CLOSE_REQUESTED.load(Ordering::SeqCst));
    rt.update(crate::on_close);
    assert!(crate::CLOSE_REQUESTED.load(Ordering::SeqCst));
}

#[test]
fn loader_result_queued_before_window_setup_is_installed_once() {
    let launch = Launch {
        fixture: Some(workspace("fixtures/m.patch")),
        ..Launch::default()
    };
    let shared = Arc::new(Shared::default());
    let (tx, rx) = std::sync::mpsc::channel();
    let data = crate::load::load(&launch, &shared, &|_| {}).unwrap();
    tx.send(crate::load::Msg::Done(Box::new(Ok(data)))).unwrap();
    let mut app = App::new(launch, shared, None, None);
    app.attach_loader(tx, rx, Arc::new(|| {}));
    assert!(app.loading_started());
    let rt = runtime(app);
    assert_eq!(rt.state.phase, Phase::Ready);
    assert_eq!(rt.state.diff.files().len(), 40);
    assert_eq!(rt.state.reloader.installs(), 1);
}

#[test]
fn window_setup_adopts_the_pending_load_and_wakes_for_what_it_already_sent() {
    use std::sync::atomic::AtomicUsize;
    let launch = Launch {
        fixture: Some(workspace("fixtures/m.patch")),
        ..Launch::default()
    };
    let shared = Arc::new(Shared::default());
    let (tx, rx) = std::sync::mpsc::channel();
    let data = crate::load::load(&launch, &shared, &|_| {}).unwrap();
    tx.send(crate::load::Msg::Done(Box::new(Ok(data)))).unwrap();
    let wake = Arc::new(std::sync::OnceLock::<rune::Waker>::new());
    *crate::PENDING.lock().unwrap() = Some(crate::PendingLoad {
        tx,
        rx,
        wake: wake.clone(),
    });
    let woken = Arc::new(AtomicUsize::new(0));
    let count = woken.clone();
    let mut app = App::new(launch, shared, None, None);
    crate::adopt_or_start(
        &mut app,
        Arc::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        }),
    );
    assert!(crate::PENDING.lock().unwrap().is_none());
    assert!(app.loading_started());
    assert_eq!(woken.load(Ordering::SeqCst), 1);
    wake.get().expect("the loader's waker is connected")();
    assert_eq!(woken.load(Ordering::SeqCst), 2);
    let rt = runtime(app);
    assert_eq!(rt.state.phase, Phase::Ready);
    assert_eq!(rt.state.reloader.installs(), 1);
}

#[test]
fn remote_reload_recovers_from_error_and_defers_one_retry_while_loading() {
    let mut a = app(story(), true);
    a.phase = Phase::Error("failed load".into());
    a.shared.push_request(rain_core::UiRequest::Reload);
    let mut rt = runtime(a);
    assert_eq!(rt.state.phase, Phase::Ready);
    let (tx, rx) = std::sync::mpsc::channel();
    let (wake, events) = std::sync::mpsc::channel();
    rt.state.attach_loader(
        tx.clone(),
        rx,
        Arc::new(move || {
            let _ = wake.send(());
        }),
    );
    let n = rt.state.reloader.installs();
    for _ in 0..1000 {
        rt.state.reload();
    }
    assert_eq!(rt.state.reloader.installs(), n);
    tx.send(crate::load::Msg::Done(Box::new(Err("gated failure".into())))).unwrap();
    rt.update(|s, tx| {
        s.poll(tx);
    });
    while rt.state.phase != Phase::Ready {
        events.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
        rt.update(|s, tx| {
            s.poll(tx);
        });
    }
    assert_eq!(rt.state.phase, Phase::Ready);
    assert_eq!(rt.state.reloader.installs(), n + 1);
}

#[test]
fn a_progress_flood_yields_and_wakes_until_completion() {
    let mut a = app(story(), false);
    let (send, recv) = std::sync::mpsc::channel();
    let wakes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = wakes.clone();
    a.attach_loader(
        send.clone(),
        recv,
        Arc::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        }),
    );
    for n in 1..=96 {
        send.send(crate::load::Msg::Progress(n.to_string())).unwrap();
    }
    send.send(crate::load::Msg::Done(Box::new(Err("finished".into())))).unwrap();
    for frame in 1..=3 {
        a.poll(&mut Tx::default());
        assert_eq!(a.phase, Phase::Loading((frame * 32).to_string()));
        assert_eq!(wakes.load(Ordering::SeqCst), frame);
    }
    a.poll(&mut Tx::default());
    assert_eq!(a.phase, Phase::Error("finished".into()));
}
