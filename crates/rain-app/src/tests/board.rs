use std::sync::Arc;
use std::time::Instant;

use rain_core::keymap::Profile;
use rain_core::{Launch, Shared};
use rain_tree::TreeFilter;
use rain_triage::Group;
use rune::{Key, Mods, Runtime};

use super::*;
use crate::app::board::{CHANGES, FORMATTING, Pick, Row, SECTION_ORDER, WAITING, section_group, section_of};

fn groups_app() -> App {
    app(workspace("crates/rain-triage/tests/fixtures/groups.patch"), false)
}

fn unfold_all(s: &mut App) {
    for sec in SECTION_ORDER {
        s.unfold_section(sec);
    }
}

/// The list's file rows, top to bottom.
fn listed(s: &App) -> Vec<usize> {
    s.listing()
        .rows
        .iter()
        .filter_map(|r| match r {
            Row::File(g) => Some(*g),
            _ => None,
        })
        .collect()
}

fn reader(s: &App) -> Vec<usize> {
    (0..s.active().files().len()).map(|l| s.global(l)).collect()
}

#[test]
fn waiting_on_you_is_the_last_section_and_drawn_last() {
    assert_eq!(SECTION_ORDER.last(), Some(&WAITING));
    let mut a = groups_app();
    seed_threads(&mut a);
    unfold_all(&mut a);
    let rt = sized_runtime(a, (1920.0, 1400.0));
    let waiting = rt.find(&format!("list-section-{WAITING}")).unwrap();
    for sec in SECTION_ORDER.into_iter().filter(|s| *s != WAITING) {
        if let Some(h) = rt.find(&format!("list-section-{sec}")) {
            assert!(h.1 < waiting.1, "section {sec} is above Waiting on you");
        }
    }
    assert!(rt.find("list-waiting").is_some());
}

#[test]
fn group_sections_start_folded_and_a_fold_survives_a_restart() {
    let mut rt = runtime(groups_app());
    assert!(rt.state.section_folded(FORMATTING), "groups start folded");
    assert!(!rt.state.section_folded(CHANGES));
    let first_ws = (0..rt.state.keys.len())
        .find(|&g| rt.state.group_of(g) == Group::FormattingOnly)
        .unwrap();
    assert!(rt.find(&format!("file-{}", rt.state.keys[first_ws])).is_none());
    tap(&mut rt, &format!("list-section-{FORMATTING}"));
    assert!(!rt.state.section_folded(FORMATTING));
    assert!(rt.find(&format!("file-{}", rt.state.keys[first_ws])).is_some());
    tap(&mut rt, &format!("list-section-{CHANGES}"));
    assert!(rt.state.section_folded(CHANGES));
    let path = rt.state.settings_path.clone().unwrap();
    let again = App::new(rt.state.launch.clone(), Arc::new(Shared::default()), None, Some(path));
    assert!(!again.section_folded(FORMATTING));
    assert!(again.section_folded(CHANGES));
}

#[test]
fn accept_marks_the_group_logs_why_spares_the_real_line_and_undoes() {
    let mut rt = runtime(groups_app());
    let s = &rt.state;
    let ws: Vec<usize> = (0..s.keys.len()).filter(|&g| s.group_of(g) == Group::FormattingOnly).collect();
    let real_line = (0..s.keys.len())
        .find(|&g| s.item(g).is_some_and(|i| i.real_line.is_some()))
        .expect("a formatting change with one real line");
    assert_eq!(section_of(s.group_of(real_line)), CHANGES, "it is read, not grouped");
    assert!(!ws.is_empty());
    let n = ws.len();
    tap(&mut rt, "accept-formatting-only");
    let s = &rt.state;
    assert!(ws.iter().all(|&g| s.is_viewed(g)));
    assert!(!s.is_viewed(real_line), "the real line is never credited");
    assert!(listed(s).contains(&real_line) || s.section_folded(CHANGES));
    assert!(s.list_order().contains(&real_line));
    let log = s.shared.lock().accepted.clone();
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].group, rain_core::Group::FormattingOnly);
    assert_eq!(log[0].files.len(), n);
    assert!(
        log[0]
            .reason
            .starts_with(&format!("{n} formatting-only accepted without reading (")),
        "{}",
        log[0].reason
    );
    assert!(rt.find("accept-snack").is_some(), "the snackbar offers Undo");
    assert!(ws.iter().all(|g| !s.list_order().contains(g)), "accepted files leave the walk");
    typed(&mut rt, "u");
    let s = &rt.state;
    assert!(ws.iter().all(|&g| !s.is_viewed(g)), "undo clears the marks");
    assert!(s.shared.lock().accepted[0].undone, "and keeps the log");
    assert!(ws.iter().all(|g| s.list_order().contains(g)));
}

#[test]
fn an_accepted_group_in_done_lists_its_files_and_undoes_on_its_own() {
    let mut rt = sized_runtime(groups_app(), (1920.0, 1400.0));
    let l = rt.state.listing();
    let groups: Vec<Group> = crate::app::board::GROUP_SECTIONS
        .iter()
        .filter(|(sec, _)| l.acceptable[*sec as usize] > 0)
        .map(|(_, g)| *g)
        .take(2)
        .collect();
    assert_eq!(groups.len(), 2, "two groups to accept");
    for g in &groups {
        let g = *g;
        rt.update(|s, tx| s.accept(g, tx));
    }
    rt.update(|s, _| s.unfold_section(crate::app::board::DONE));
    settle(&mut rt);
    let first: Vec<usize> = rt.state.shared.lock().accepted[0]
        .files
        .iter()
        .filter_map(|k| rt.state.index_of(k))
        .collect();
    assert!(first.iter().all(|g| !rt.state.list_order().contains(g)));
    let file = |rt: &Runtime<App>, g: usize| format!("done-file-{}", rt.state.keys[g]);
    assert!(rt.find(&file(&rt, first[0])).is_none(), "folded until pressed");

    tap(&mut rt, "done-0");
    for &g in &first {
        assert!(rt.find(&file(&rt, g)).is_some(), "the accepted file {g} is listed");
    }
    let key = file(&rt, first[0]);
    tap(&mut rt, &key);
    let a = rt.state.active();
    let l = rt.state.local(first[0]).unwrap();
    assert!(!a.collapsed(l), "a listed file opens");
    let head = a.file_rows()[l] as usize;
    assert!(a.visible_rows().contains(&head), "and scrolls into view");

    tap(&mut rt, "undo-accept-0");
    let log = rt.state.shared.lock().accepted.clone();
    assert!(log[0].undone && !log[1].undone, "the pressed group only, not the newest");
    let s = &rt.state;
    assert!(
        first.iter().all(|&g| !s.is_viewed(g) && s.list_order().contains(&g)),
        "back in its section"
    );
    assert!(rt.find("done-0").is_none() && rt.find("done-1").is_some());
    typed(&mut rt, "u");
    assert!(rt.state.shared.lock().accepted[1].undone, "u still undoes the newest left");
}

#[test]
fn accept_hints_follow_the_profile() {
    let help = |rt: &Runtime<App>, key: &str| {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .and_then(|e| e.help)
    };
    let mut rt = sized_runtime(groups_app(), (1920.0, 1400.0));
    let g = crate::app::board::GROUP_SECTIONS
        .iter()
        .find(|(sec, _)| rt.state.listing().acceptable[*sec as usize] > 0)
        .map(|(_, g)| *g)
        .unwrap();
    rt.update(|s, tx| s.accept(g, tx));
    rt.update(|s, _| s.unfold_section(crate::app::board::DONE));
    settle(&mut rt);
    for (p, undo, viewed) in [
        (Profile::Vim, "u", "Space"),
        (Profile::VsCode, "Ctrl+Z", "Ctrl+Enter"),
        (Profile::JetBrains, "Ctrl+Z", "Ctrl+Enter"),
    ] {
        let [undo, viewed] = [undo, viewed].map(shortcut_label);
        rt.update(|s, _| {
            s.set_profile(p);
            if let Some((_, at)) = &mut s.board.snack {
                *at = Instant::now();
            }
        });
        settle(&mut rt);
        assert_eq!(help(&rt, "accept-snack-action"), Some(format!("Undo the accept  {undo}")), "{p:?}");
        let row = help(&rt, "undo-accept-0").unwrap_or_default();
        assert!(row.ends_with(&format!("unviewed  {undo} for the latest")), "{p:?}: {row}");
        rt.update(|s, tx| s.accept_group(tx));
        assert_eq!(
            rt.state.status,
            format!("Real changes are read one by one · {viewed} marks this file viewed"),
            "{p:?}"
        );
    }
}

#[test]
fn shift_a_accepts_the_current_files_group_and_refuses_real_changes() {
    let mut rt = runtime(groups_app());
    let first = rt.state.current().unwrap();
    assert!(rt.state.group_of(first).is_change());
    press(&mut rt, Key::Text("A".into()), shift());
    assert!(
        rt.state.status.starts_with("Real changes are read one by one"),
        "{}",
        rt.state.status
    );
    let lock = (0..rt.state.keys.len()).find(|&g| rt.state.group_of(g) == Group::Lockfile).unwrap();
    press(&mut rt, Key::Text("S".into()), shift());
    rt.update(|s, tx| s.goto_file(lock, tx));
    settle(&mut rt);
    assert_eq!(rt.state.current(), Some(lock));
    press(&mut rt, Key::Text("A".into()), shift());
    assert!(rt.state.is_viewed(lock));
    assert!(rt.state.status.contains("lockfile accepted without reading"), "{}", rt.state.status);
}

#[test]
fn the_filter_narrows_the_list_and_the_reader_to_the_same_files_in_order() {
    let mut a = app(story(), true);
    unfold_all(&mut a);
    let mut rt = runtime(a);
    rt.update(|s, _| {
        s.apply_filter(&TreeFilter {
            text: "voucher".into(),
            ..TreeFilter::default()
        })
    });
    settle(&mut rt);
    let s = &rt.state;
    let list = listed(s);
    assert!(!list.is_empty() && list.len() < s.keys.len(), "{list:?}");
    assert_eq!(list, reader(s));
    assert!(list.iter().all(|&g| s.keys[g].to_lowercase().contains("voucher")));
    for sec in SECTION_ORDER {
        if let Some(g) = section_group(sec) {
            assert_eq!(
                s.listing().shown[sec as usize],
                list.iter().filter(|&&f| s.group_of(f) == g).count()
            );
        }
    }
}

#[test]
fn the_walk_is_the_list_order() {
    let mut a = app(story(), true);
    unfold_all(&mut a);
    let rt = runtime(a);
    assert_eq!(rt.state.walk_order(), listed(&rt.state));
    assert_eq!(rt.state.walk_order().len(), rt.state.keys.len());
}

#[test]
fn the_board_single_scene_shows_its_group_card() {
    let spec = crate::spec();
    let scene = spec.scenes.iter().find(|(n, _)| *n == "board-single").expect("the scene").1;
    let mut a = app(story(), true);
    scene(&mut a);
    let rt = runtime(a);
    assert!(rt.state.single_mode());
    assert!(rt.find("group-card").is_some());
    assert!(rt.find("empty").is_none(), "not \"No changes.\" beside a full list");
    let accept = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("card-accept")).unwrap();
    assert!(!accept.label.unwrap_or_default().contains("Space"), "no key on the button");
    assert_eq!(accept.help.as_deref(), Some("Accept this group's files  Space"));
}

#[test]
fn file_at_a_time_shows_one_item_and_pages() {
    let mut rt = runtime(app(story(), true));
    let first = rt.state.current().unwrap();
    press(&mut rt, Key::Text("S".into()), shift());
    assert!(rt.state.single_mode());
    assert_eq!(rt.state.shared.lock().ui.reader, rain_core::ReaderMode::Single);
    assert_eq!(reader(&rt.state), vec![first], "one file, the one we were on");
    let order = rt.state.pick_order();
    typed(&mut rt, "]");
    assert_eq!(rt.state.board.pick, order[1]);
    match order[1] {
        Pick::File(g) => {
            assert_eq!(reader(&rt.state), vec![g]);
            let key = rt.state.keys[g].clone();
            assert_eq!(rt.state.current(), Some(g), "the list selects the file the reader shows");
            assert!(rt.find(&format!("file-{key}")).is_some());
        }
        p => panic!("{p:?}"),
    }
    typed(&mut rt, "[");
    assert_eq!(reader(&rt.state), vec![first]);
    let group = *order.iter().find(|p| matches!(p, Pick::Group(_))).expect("a group card");
    rt.update(|s, tx| s.open_pick(group, tx));
    settle(&mut rt);
    assert!(rt.find("group-card").is_some());
    assert!(rt.state.active().files().is_empty());
    press(&mut rt, Key::Text("S".into()), shift());
    assert!(!rt.state.single_mode());
    assert_eq!(rt.state.active().files().len(), rt.state.keys.len(), "stream again");
}

#[test]
fn space_in_file_at_a_time_is_done_and_next() {
    let mut rt = runtime(app(story(), true));
    press(&mut rt, Key::Text("S".into()), shift());
    let first = rt.state.current().unwrap();
    press(&mut rt, Key::Text(" ".into()), Mods::default());
    assert!(rt.state.is_viewed(first));
    assert_ne!(rt.state.current(), Some(first));
    assert_eq!(reader(&rt.state).len(), 1);
}

#[test]
fn the_picker_finds_vouchers_controller_by_vsc_and_jumps() {
    let mut rt = runtime(app(story(), true));
    press(&mut rt, Key::Command('p'), ctrl());
    assert!(rt.state.layout.is_open(Overlay::Picker));
    assert!(rt.find("picker").is_some());
    typed(&mut rt, "vsc");
    let rows = rt.state.picker_rows();
    assert_eq!(rows[0].label, "VouchersController.cs", "{rows:?}");
    assert!(rt.find("picker-preview").is_some());
    press(&mut rt, Key::Enter, Mods::default());
    assert!(!rt.state.layout.is_open(Overlay::Picker));
    assert!(!rt.state.typing());
    let g = rt.state.current().unwrap();
    assert!(rt.state.keys[g].ends_with("VouchersController.cs"));

    rt.update(|s, _| s.toggle_zoom());
    settle(&mut rt);
    press(&mut rt, Key::Command('p'), ctrl());
    typed(&mut rt, "accountservice");
    press(&mut rt, Key::Enter, ctrl());
    assert!(rt.state.layout.is_zoomed(), "Ctrl+Enter stays zoomed");
    assert!(rt.state.keys[rt.state.current().unwrap()].ends_with("AccountService.cs"));
    press(&mut rt, Key::Command('p'), ctrl());
    typed(&mut rt, "vsc");
    press(&mut rt, Key::Enter, Mods::default());
    assert!(!rt.state.layout.is_zoomed(), "Enter restores the layout");
}

#[test]
fn the_status_bar_follows_a_picker_jump_from_a_line_in_another_file() {
    let mut rt = runtime(app(story(), true));
    let n = rt.state.diff.files()[0].lines.iter().find(|l| l.new != 0).unwrap().new;
    rt.update(move |s, _| {
        s.active_mut()
            .set_cursor(Some((0, rain_diffview::LineRef::new(rain_core::Side::New, n))))
    });
    settle(&mut rt);
    press(&mut rt, Key::Command('p'), ctrl());
    typed(&mut rt, "vsc");
    press(&mut rt, Key::Enter, Mods::default());
    let g = rt.state.current().unwrap();
    assert!(rt.state.keys[g].ends_with("VouchersController.cs"), "{}", rt.state.keys[g]);
    let order = rt.state.walk_order();
    let want = format!("File {} of {}", order.iter().position(|&x| x == g).unwrap() + 1, order.len());
    let shown = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("status-hints"))
        .and_then(|e| e.label)
        .unwrap_or_default();
    assert!(shown.starts_with(&want), "{shown:?} should start with {want:?}");
}

#[test]
fn the_picker_lists_groups_and_waiting_threads() {
    let mut a = app(story(), true);
    seed_threads(&mut a);
    let rt = runtime(a);
    let kinds: Vec<&str> = rt.state.picker_rows().iter().map(|e| e.kind).collect();
    for k in ["File", "Group", "Map", "Waiting"] {
        assert!(kinds.contains(&k), "{k}: {kinds:?}");
    }
}

#[test]
fn history_shortcuts_walk_the_jump_history() {
    let mut rt = runtime(app(story(), true));
    let a = rt.state.current().unwrap();
    let b = rt.state.keys.len() - 1;
    let c = 2;
    rt.update(|s, tx| s.goto_file(b, tx));
    settle(&mut rt);
    rt.update(|s, tx| s.goto_file(c, tx));
    settle(&mut rt);
    let (back, forward, mods) = if cfg!(target_os = "macos") {
        (Key::Command('['), Key::Command(']'), ctrl())
    } else {
        (Key::Left, Key::Right, Mods::ALT)
    };
    press(&mut rt, back.clone(), mods);
    assert_eq!(rt.state.current(), Some(b));
    press(&mut rt, back, mods);
    assert_eq!(rt.state.current(), Some(a));
    press(&mut rt, forward.clone(), mods);
    assert_eq!(rt.state.current(), Some(b));
    press(&mut rt, forward.clone(), mods);
    assert_eq!(rt.state.current(), Some(c));
    press(&mut rt, forward, mods);
    assert_eq!(rt.state.status, "No later place");
}

#[test]
fn changes_switch_to_folders_and_back() {
    let mut rt = runtime(app(story(), true));
    tap(&mut rt, "changes-mode");
    assert!(rt.state.board.folders);
    assert!(rt.find("rain-tree").is_some(), "the folder tree");
    tap(&mut rt, "changes-mode");
    assert!(!rt.state.board.folders);
    assert!(rt.find("list-scroll").is_some());
}

/// List build and scroll timings on the generated l fixture:
/// `RAIN_L_PATCH=… cargo test -p rain-app --release board_timings -- --ignored --nocapture`.
#[test]
#[ignore = "needs fixtures/gen/l"]
fn board_timings() {
    let path = std::env::var_os("RAIN_L_PATCH").map_or_else(|| workspace("fixtures/gen/l/diff.patch"), std::path::PathBuf::from);
    if !path.exists() {
        println!("no {}", path.display());
        return;
    }
    let mut a = app_with(Launch {
        session: "t".into(),
        fixture: Some(path),
        ..Launch::default()
    });
    unfold_all(&mut a);
    let mut build: f64 = 0.0;
    for i in 0..10 {
        a.toggle_changes_mode();
        let t = Instant::now();
        let l = a.listing();
        build = build.max(ms(t));
        assert!(!l.rows.is_empty(), "{i}");
    }
    if a.board.folders {
        a.toggle_changes_mode();
    }
    let rows = a.listing().rows.len();
    let mut rt = sized_runtime(a, (1920.0, 1080.0));
    let mut worst: f64 = 0.0;
    let (x, y) = rt.find("list-scroll").unwrap();
    for _ in 0..60 {
        let t = Instant::now();
        rt.wheel(x, y, 120.0);
        rt.frame(1.0 / 60.0);
        worst = worst.max(ms(t));
    }
    println!(
        "l: {} files, {rows} rows, list build worst {build:.2} ms, scroll frame worst {worst:.2} ms",
        rt.state.keys.len()
    );
    assert!(build < 5.0, "{build:.2} ms");
    assert!(worst < 16.0, "{worst:.2} ms");
}

fn text_of(rt: &Runtime<App>, key: &str) -> String {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .and_then(|e| e.text.or(e.label))
        .unwrap_or_default()
}

#[test]
fn a_list_click_makes_the_file_current_even_with_the_cursor_on_another() {
    let mut rt = sized_runtime(app(story(), true), (1920.0, 1080.0));
    rt.update(|s, _| s.set_reader_tab(crate::app::ReaderTab::Changes));
    settle(&mut rt);
    let order = rt.state.list_order();
    let n = rt.state.active().files().len();
    let a = order[0];
    let b = order[1..]
        .iter()
        .copied()
        .find(|&g| rt.state.group_of(g).is_change() && rt.state.local(g).is_some_and(|l| l + 1 < n))
        .unwrap();
    let place = order.iter().position(|&x| x == b).unwrap() + 1;
    let line = |s: &App, g: usize| {
        let f = &s.diff.files()[g];
        f.lines.iter().find(|l| l.new != 0).map(|l| l.new).unwrap()
    };
    let at = rain_diffview::LineRef::new(rain_core::Side::New, line(&rt.state, a));
    rt.update(|s, tx| s.goto_line(a, at, tx));
    settle(&mut rt);
    assert_eq!(rt.state.current(), Some(a), "the cursor's file");
    let row_key = format!("file-{}", rt.state.keys[b]);
    tap(&mut rt, &row_key);
    assert_eq!(rt.state.current(), Some(b), "the clicked file is current");
    let want = format!("File {place} of {}", order.len());
    assert!(text_of(&rt, "status-hints").starts_with(&want), "{}", text_of(&rt, "status-hints"));
    let row = rt.find(&row_key).unwrap();
    let bar = rt.find("current-bar").expect("a current row");
    assert!(
        (bar.1 - row.1).abs() < 2.0,
        "the list highlights the clicked file: {bar:?} vs {row:?}"
    );
    let next = rt.state.global(rt.state.local(b).unwrap() + 1);
    typed(&mut rt, "]");
    assert_eq!(rt.state.current(), Some(next), "] goes on from the clicked file");
}

#[test]
fn folded_groups_and_their_accept_stay_in_view_and_the_changes_read_under_must_review_review_and_skim() {
    let a = groups_app();
    let l = a.listing();
    let at = |r: &Row| l.rows.iter().position(|x| x == r);
    let changes = at(&Row::Header(CHANGES)).unwrap();
    assert!(
        at(&Row::Header(FORMATTING)).is_none() && l.footer.contains(&FORMATTING),
        "pinned, not scrolled"
    );
    let subs: Vec<Group> = l.rows[changes..]
        .iter()
        .filter_map(|r| match r {
            Row::Sub(g) => Some(*g),
            _ => None,
        })
        .collect();
    assert!(
        !subs.is_empty() && subs.windows(2).all(|w| w[0] != w[1]),
        "one heading per group: {subs:?}"
    );
    assert_eq!(l.changes.iter().sum::<usize>(), l.shown[CHANGES as usize]);
    let listed_changes: Vec<usize> = l.rows[changes..]
        .iter()
        .filter_map(|r| match r {
            Row::File(g) => Some(*g),
            _ => None,
        })
        .collect();
    let walk: Vec<usize> = a.list_order().into_iter().filter(|g| a.group_of(*g).is_change()).collect();
    assert_eq!(listed_changes, walk, "the walk reads the changes in the list's order");
    let mut rt = sized_runtime(a, (1366.0, 768.0));
    let (_, y) = rt.find("accept-formatting-only").expect("Accept shows at rest, without a hover");
    assert!(y < 768.0 - 28.0, "inside the window: {y}");
    let (x, sy) = rt.find("list-scroll").unwrap();
    rt.wheel(x, sy, -3000.0);
    settle(&mut rt);
    assert_eq!(rt.find("accept-formatting-only").map(|p| p.1), Some(y), "it does not scroll away");
    assert!(
        text_of(&rt, "list-sub-must").contains("Must review") || rt.find("list-sub-review").is_some(),
        "the chips' words"
    );
}

#[test]
fn filtering_changes_the_shown_count_but_keeps_group_progress() {
    let mut a = groups_app();
    for (i, item) in a.board.items.iter_mut().enumerate() {
        item.group = match i {
            0 | 1 => Group::Review,
            2 | 3 => Group::Skim,
            _ => Group::Tests,
        };
    }
    for i in [0, 2] {
        a.set_viewed(a.index_of(&a.board.items[i].key).unwrap(), true);
    }
    let mut rt = runtime(a);
    let check = |rt: &Runtime<App>, n: usize| {
        let elements = rt.elements();
        for (name, count) in [("Review", "1 of 2 viewed".to_owned()), ("Skim", n.to_string())] {
            let label = format!("{name}, {n} files, {count}");
            let header = elements
                .iter()
                .position(|e| !e.exiting && e.key.as_deref() == Some("sub") && e.label.as_deref() == Some(label.as_str()))
                .unwrap_or_else(|| panic!("missing header {label}"));
            assert!(
                elements
                    .iter()
                    .any(|e| e.parent == Some(header) && e.text.as_deref() == Some(count.as_str()))
            );
        }
        assert!(rt.find("progress").is_none());
    };
    check(&rt, 2);
    rt.update(|s, _| {
        s.apply_filter(&TreeFilter {
            unviewed_only: true,
            ..Default::default()
        })
    });
    settle(&mut rt);
    check(&rt, 1);
}

#[test]
fn a_filter_hides_empty_groups() {
    let mut rt = runtime(groups_app());
    assert!(rt.find(&format!("list-section-{FORMATTING}")).is_some());
    let only = rt.state.keys[rt.state.list_order()[0]].clone();
    rt.update(|s, _| {
        s.apply_filter(&TreeFilter {
            text: only.clone(),
            ..TreeFilter::default()
        })
    });
    settle(&mut rt);
    assert!(rt.find(&format!("list-section-{FORMATTING}")).is_none(), "no file of it matches");
    assert!(rt.find(&format!("list-section-{CHANGES}")).is_some());
}

#[test]
fn waiting_starts_folded_reads_plain_text_and_follows_the_filter() {
    let mut a = app(story(), true);
    seed_threads(&mut a);
    let g = a.list_order()[0];
    let path = a.diff.files()[g].path.clone();
    let repo = a.repo_tag(g).to_owned();
    let line = a.diff.files()[g].lines.iter().find(|l| l.new != 0).unwrap().new;
    a.mutate(|ss| {
        rain_comments::ops::add_thread(
            ss,
            &repo,
            &path,
            rain_core::Anchor::Line {
                side: rain_core::Side::New,
                line,
            },
            "**`ask` events can be skipped** for good. More here.",
            Some("claude"),
            None,
        );
    });
    let mut rt = runtime(a);
    assert!(rt.state.section_folded(WAITING), "a one-line header until opened");
    assert!(rt.find("list-waiting").is_none());
    assert!(rt.find(&format!("list-section-{WAITING}")).is_some());
    rt.update(|s, _| s.unfold_section(WAITING));
    settle(&mut rt);
    let texts: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(
        texts.iter().any(|t| t.contains("claude: ask events can be skipped for good.")),
        "{texts:?}"
    );
    assert!(
        !texts
            .iter()
            .any(|t| t.starts_with("claude:") && (t.contains("**") || t.contains('`')))
    );
    rt.update(|s, _| {
        s.apply_filter(&TreeFilter {
            text: "no-such-file-anywhere".into(),
            ..TreeFilter::default()
        })
    });
    settle(&mut rt);
    assert!(rt.find("list-waiting").is_none(), "no waiting thread is on a file the filter shows");
}

/// The groups fixture with its first diff file's group already accepted, so the list starts
/// elsewhere.
fn landing_app(place: Option<rain_core::ReadingPlace>) -> Runtime<App> {
    let session = rain_core::Session {
        accepted: vec![rain_core::AcceptedGroup {
            group: rain_core::Group::Must,
            files: vec!["src/Api/PaymentsController.cs".into()],
            reason: "accepted".into(),
            ..Default::default()
        }],
        place,
        ..Default::default()
    };
    let mut a = App::new(
        Launch {
            session: "landing".into(),
            fixture: Some(workspace("crates/rain-triage/tests/fixtures/groups.patch")),
            ..Launch::default()
        },
        Arc::new(Shared::new(session)),
        None,
        None,
    );
    a.load_now();
    sized_runtime(a, (1600.0, 400.0))
}

#[test]
fn a_fresh_session_opens_at_the_lists_first_file() {
    let rt = landing_app(None);
    assert_eq!(rt.state.keys[0], "src/Api/PaymentsController.cs");
    let order = rt.state.list_order();
    assert_ne!(order[0], 0, "the accepted first diff file is not in the list");
    assert_eq!(rt.state.current(), Some(order[0]));
}

#[test]
fn a_saved_place_wins_over_the_lists_first_file() {
    let fresh = landing_app(None);
    let saved = fresh.state.list_order()[2];
    let rt = landing_app(Some(rain_core::ReadingPlace {
        file: fresh.state.keys[saved].clone(),
        ..Default::default()
    }));
    assert_ne!(saved, fresh.state.list_order()[0]);
    assert_eq!(rt.state.current(), Some(saved));
}

/// Long file names a few folders deep, as in a 100+ file .NET change, with the list `width` wide.
fn long_names(width: f32) -> Runtime<App> {
    let patch: String = [
        "src/Api/Features/Settings/AdditionalServices/AdditionalServicesController.cs",
        "src/Api/Features/Settings/Branches/BranchesController.cs",
        "src/Api/Features/Settings/CrewBaseRates/CrewBaseRatesController.cs",
        "src/Api/Features/Tags/TagsController.cs",
        "src/Api/Features/Settings/Tags/LeadSourcesController.cs",
    ]
    .iter()
    .map(|p| {
        format!(
            "diff --git a/{p} b/{p}\nnew file mode 100644\nindex 0000000..1111111\n--- /dev/null\n+++ b/{p}\n@@ -0,0 +1,3 @@\n+a\n+b\n+c\n"
        )
    })
    .collect();
    let mut a = app_with(Launch {
        session: "t".into(),
        fixture: Some(patch_file("long.patch", patch)),
        ..Launch::default()
    });
    a.sidebar = crate::app::layout::list_pane(width, true);
    unfold_all(&mut a);
    sized_runtime(a, (1366.0, 768.0))
}

#[test]
fn a_folder_hint_too_narrow_to_read_is_dropped_and_the_name_and_counts_keep_their_room() {
    let (mut dropped, mut shown) = (0, 0);
    for w in [284.0, 300.0, 320.0, 340.0, 358.0] {
        let rt = long_names(w);
        let els = rt.elements();
        for (i, _) in els
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.exiting && e.key.as_deref() == Some("row"))
        {
            let texts: Vec<_> = els.iter().filter(|e| e.parent == Some(i) && e.role == "text").collect();
            let name = texts[0];
            let plus = els
                .iter()
                .find(|e| e.text.as_deref().is_some_and(|t| t.starts_with('+')) && e.parent.is_some_and(|p| els[p].parent == Some(i)))
                .unwrap();
            match texts.iter().find(|e| e.text.as_deref().is_some_and(|t| t.contains(" · "))) {
                Some(hint) => {
                    shown += 1;
                    assert!(hint.rect[2] >= 30.0, "at {w}: a stub of {:?} {}pt wide", hint.text, hint.rect[2]);
                    let whole = rune::text::advance(name.text.as_deref().unwrap(), crate::theme::TYPE.ui);
                    assert!(name.rect[2] >= whole - 1.0, "at {w}: {:?} is cut for its folder", name.text);
                    let gap = plus.rect[0] - (hint.rect[0] + hint.rect[2]);
                    assert!(gap >= 5.5, "at {w}: the counts keep their gap: {gap}");
                }
                None => {
                    dropped += 1;
                    assert!(plus.rect[0] - (name.rect[0] + name.rect[2]) >= 5.5);
                }
            }
        }
    }
    assert!(dropped > 0 && shown > 0, "dropped {dropped}, shown {shown}");
}

#[test]
fn files_with_comments_wear_a_tinted_count_that_moves_nothing() {
    let mut a = app(story(), true);
    seed_threads(&mut a);
    unfold_all(&mut a);
    let rt = sized_runtime(a, (1600.0, 1000.0));
    let els = rt.elements();
    let live = |key: &str| {
        els.iter()
            .enumerate()
            .filter(|(_, e)| !e.exiting && e.key.as_deref() == Some(key))
            .collect::<Vec<_>>()
    };
    let rows = live("row");
    let pills = live("threads");
    assert!(!pills.is_empty() && pills.len() < rows.len(), "some files have comments, some not");
    for (i, p) in &pills {
        assert_ne!(p.fill, rune::Color::TRANSPARENT, "the count sits on a tinted pill");
        let row = &els[p.parent.unwrap()];
        assert!(
            p.rect[1] >= row.rect[1] && p.rect[1] + p.rect[3] <= row.rect[1] + row.rect[3],
            "inside its row"
        );
        let ink = els
            .iter()
            .find(|e| e.parent == Some(*i) && e.role == "text")
            .and_then(|e| e.text_color)
            .unwrap();
        let dir = els
            .iter()
            .filter(|e| e.parent == p.parent && e.role == "text")
            .filter_map(|e| e.text_color)
            .collect::<Vec<_>>();
        assert!(!dir.contains(&ink), "the count's ink differs from the row's other text");
    }
    let h = rows[0].1.rect[3];
    assert!(rows.iter().all(|(_, r)| (r.rect[3] - h).abs() < 0.5), "every row keeps one height");
}
