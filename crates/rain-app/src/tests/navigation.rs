use rain_core::{Side, command::Command};
use rain_diffview::{LineRef, SCROLL_KEY};
use rune::{Key, Mods, Runtime};

use super::*;
use crate::app::{Overlay, OverviewDepth, ReaderTab};

fn command(rt: &mut Runtime<App>, command: Command) {
    rt.update(|s, tx| {
        s.run(command, tx);
    });
    settle(rt);
}

fn cursor(rt: &Runtime<App>) -> (usize, LineRef) {
    let (l, at) = rt.state.active().cursor().unwrap();
    (rt.state.global(l), at)
}

fn line(rt: &mut Runtime<App>, g: usize, at: LineRef) {
    rt.update(|s, tx| s.goto_line(g, at, tx));
    settle(rt);
}

#[test]
fn history_restores_same_file_side_column_and_viewport() {
    let patch = format!(
        "diff --git a/review.txt b/review.txt\n--- a/review.txt\n+++ b/review.txt\n@@ -1,90 +1,90 @@\n{}",
        (1..=90).map(|i| format!("-before line {i}\n+after line {i}\n")).collect::<String>()
    );
    let mut rt = sized_runtime(app(patch_file("history.patch", patch), false), (1040.0, 600.0));
    let a = LineRef::new(Side::Old, 12);
    let b = LineRef::new(Side::New, 63);
    line(&mut rt, 0, a);
    typed(&mut rt, "w");
    let column = rt.state.active().cursor_byte().unwrap();
    assert!(column > 0);
    let start = rt.state.active().scroll_offset();
    rt.update(|_, tx| tx.scroll_to_y(SCROLL_KEY, start + 7.0));
    settle(&mut rt);
    let before = rt.state.active().scroll_offset();

    line(&mut rt, 0, b);
    assert_eq!(cursor(&rt), (0, b));
    let version = rt.state.mirror.version;
    let viewed = rt.state.mirror.viewed.len();
    command(&mut rt, Command::Back);
    assert_eq!(cursor(&rt), (0, a));
    assert_eq!(rt.state.active().cursor_byte(), Some(column));
    assert!(
        (rt.state.active().scroll_offset() - before).abs() <= 1.0,
        "the partially visible row is restored"
    );
    command(&mut rt, Command::Forward);
    assert_eq!(cursor(&rt), (0, b));
    assert_eq!(rt.state.mirror.version, version);
    assert_eq!(rt.state.mirror.viewed.len(), viewed);
}

#[test]
fn history_keeps_forward_after_noops_and_skips_deleted_files() {
    let files = |names: &[char]| {
        names
            .iter()
            .map(|name| {
                let lines = (1..=90).map(|i| format!("+{name} line {i}\n")).collect::<String>();
                format!(
                    "diff --git a/{name}.txt b/{name}.txt\nnew file mode 100644\n--- /dev/null\n+++ b/{name}.txt\n@@ -0,0 +1,90 @@\n{lines}"
                )
            })
            .collect::<String>()
    };
    let path = patch_file("history-reload.patch", files(&['a', 'b', 'c', 'd']));
    let mut rt = runtime(app(path.clone(), false));
    let at = LineRef::new(Side::New, 20);
    for key in ["a.txt", "b.txt", "c.txt"] {
        let g = rt.state.keys.iter().position(|k| k.ends_with(key)).unwrap();
        line(&mut rt, g, at);
    }
    std::fs::write(path, files(&['a', 'c', 'd'])).unwrap();
    rt.update(|s, _| s.load_now());
    settle(&mut rt);
    let key = |rt: &Runtime<App>| rt.state.current_key().unwrap();
    assert!(key(&rt).ends_with("c.txt"));
    command(&mut rt, Command::Back);
    assert!(key(&rt).ends_with("a.txt"));
    let g = rt.state.current().unwrap();
    line(&mut rt, g, at);
    assert!(rt.state.can_jump_history(false));
    command(&mut rt, Command::Forward);
    assert!(key(&rt).ends_with("c.txt"));
    command(&mut rt, Command::Back);
    line(&mut rt, g, LineRef::new(Side::New, 30));
    assert!(!rt.state.can_jump_history(false));
}

#[test]
fn history_return_to_overview_cite_restores_section_and_scroll() {
    let mut a = app(story(), true);
    a.mutate(|s| {
        s.brief = Some(story_brief());
        s.bump_brief();
    });
    a.set_reader_tab(ReaderTab::Overview);
    a.set_overview_depth(OverviewDepth::Detailed);
    let mut rt = sized_runtime(a, (1040.0, 600.0));
    rt.update(|s, tx| {
        s.focus_section("how.2");
        tx.scroll_to_y("overview", 260.0);
    });
    settle(&mut rt);
    let overview_y = |rt: &Runtime<App>| {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("overview-body"))
            .unwrap()
            .rect[1]
    };
    let y = overview_y(&rt);
    rt.update(|s, tx| s.goto_cite("server/src/Services/VoucherService.cs", Some((12, 12)), Side::New, tx));
    settle(&mut rt);
    assert_eq!(rt.state.reader_tab(), ReaderTab::Changes);
    command(&mut rt, Command::Back);
    assert_eq!(rt.state.reader_tab(), ReaderTab::Overview);
    assert_eq!(rt.state.brief.focus.as_deref(), Some("how.2"));
    assert!((overview_y(&rt) - y).abs() <= 1.0);
    command(&mut rt, Command::Forward);
    assert_eq!(rt.state.reader_tab(), ReaderTab::Changes);
}

#[test]
fn history_steps_through_map_and_tabs() {
    let mut rt = runtime(app(story(), true));
    tap(&mut rt, "tool-map");
    assert!(rt.state.layout.is_open(Overlay::Map));
    rt.update(|s, _| s.diagram.selected = Some("voucher-service".into()));
    settle(&mut rt);
    rt.update(|s, tx| {
        s.diagram.zoom = rain_diagram::Zoom::Custom(3.0);
        tx.scroll_to_instant(crate::app::MAP_SCROLL, 120.0, 150.0);
    });
    settle(&mut rt);
    let pan = rt.state.diagram.scroll.get();
    assert!(pan[0] > 0.0 || pan[1] > 0.0);
    tap(&mut rt, "map-open");
    assert!(!rt.state.layout.is_open(Overlay::Map));
    command(&mut rt, Command::Back);
    assert!(rt.state.layout.is_open(Overlay::Map));
    assert_eq!(rt.state.diagram.selected.as_deref(), Some("voucher-service"));
    assert_eq!(rt.state.diagram.zoom, rain_diagram::Zoom::Custom(3.0));
    assert_eq!(rt.state.diagram.scroll.get(), pan);
    tap(&mut rt, "tab-overview");
    assert_eq!(rt.state.reader_tab(), ReaderTab::Overview);
    command(&mut rt, Command::Back);
    assert!(rt.state.layout.is_open(Overlay::Map));
}

#[test]
fn history_finds_hunks_in_a_filtered_single_file() {
    let mut rt = runtime(app(story(), true));
    let key = rt
        .state
        .keys
        .iter()
        .find(|key| key.ends_with("VoucherService.cs") && !key.ends_with("IVoucherService.cs"))
        .unwrap()
        .clone();
    rt.update(|s, _| {
        s.apply_filter(&rain_tree::TreeFilter {
            text: "VoucherService.cs".into(),
            ..Default::default()
        });
    });
    settle(&mut rt);
    rt.update(|s, tx| s.goto_key(&key, tx));
    settle(&mut rt);
    command(&mut rt, Command::ToggleReaderMode);
    assert!(rt.state.single_mode());
    assert!(rt.state.filter_active());

    press(&mut rt, Key::Text("n".into()), Mods::default());
    let hunk = cursor(&rt);
    rt.update(|s, tx| {
        s.open_find();
        s.find.edit.text = "Voucher".into();
        s.find_step(true, tx);
    });
    settle(&mut rt);
    let hit = cursor(&rt);
    assert_ne!(hit, hunk);
    command(&mut rt, Command::Back);
    assert_eq!(cursor(&rt), hunk);
    command(&mut rt, Command::Forward);
    assert_eq!(cursor(&rt), hit);
    assert!(rt.state.filter_active());
    assert!(rt.state.single_mode());
}

#[test]
fn history_buttons_and_side_mouse_work_at_minimum_window_width() {
    use rune::PointerButton;

    let mut rt = sized_runtime(app(story(), true), (900.0, 560.0));
    let info = |rt: &Runtime<App>, key: &str| rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).unwrap();
    let back = info(&rt, "tool-back");
    assert_eq!(back.label.as_deref(), Some("Back"));
    assert_eq!(back.help, Some(crate::keys::tip("Back", Command::Back)));
    assert!(back.disabled && info(&rt, "tool-forward").disabled);
    assert!(info(&rt, "tool-conversation").rect[0] + info(&rt, "tool-conversation").rect[2] <= 900.0);

    let first = rt.state.current();
    let g = rt.state.keys.len() - 1;
    rt.update(|s, tx| s.goto_file(g, tx));
    settle(&mut rt);
    assert!(!info(&rt, "tool-back").disabled);
    tap(&mut rt, "tool-back");
    assert_eq!(rt.state.current(), first);
    assert!(!info(&rt, "tool-forward").disabled);

    let (x, y) = rt.find("reader-tool").unwrap();
    rt.button_down(x, y, PointerButton::Forward);
    rt.button_up(x, y, PointerButton::Forward);
    settle(&mut rt);
    assert_eq!(rt.state.current(), Some(g));
    rt.button_down(x, y, PointerButton::Back);
    rt.button_up(x, y, PointerButton::Back);
    settle(&mut rt);
    assert_eq!(rt.state.current(), first);
}
