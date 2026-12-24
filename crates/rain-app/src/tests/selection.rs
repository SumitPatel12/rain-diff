use rain_comments::ComposerMode;
use rain_core::{Anchor, EventKind, LineKind, Side, ThreadKind};
use rain_diffview::LineRef;
use rune::{ElementInfo, Key, Mods, Runtime};

use super::*;
use crate::settings::ViewLayout;

fn tick(rt: &mut Runtime<App>) {
    rt.frame(1.0 / 60.0);
}

fn el(rt: &Runtime<App>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn click(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    rt.pointer_move(x, y);
    tick(rt);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

/// The first file's added lines (new numbers) with at least `min` characters of code.
fn added_lines(rt: &Runtime<App>, min: usize) -> Vec<u32> {
    let f = &rt.state.diff.files()[0];
    f.lines
        .iter()
        .filter(|l| l.kind == LineKind::Added && f.text[l.start as usize..l.end as usize].trim().len() >= min)
        .map(|l| l.new)
        .collect()
}

/// The code text of new line `n` of the first file, in either layout.
fn code(rt: &Runtime<App>, n: u32) -> ElementInfo {
    let a = rt.state.active();
    let row = a
        .row_of_line(0, LineRef::new(Side::New, n))
        .and_then(|r| a.row_key(r as usize))
        .unwrap();
    let ends = [
        format!("/{row}/new/code/text"),
        format!("/{row}/line/new/code/text"),
        format!("/{row}/code/text"),
        format!("/{row}/line/code/text"),
    ];
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && ends.iter().any(|end| e.path.ends_with(end.as_str())))
        .unwrap_or_else(|| panic!("no code text for line {n}"))
}

/// Presses at the start of line `from`'s code and drags 120pt into line `to`'s; `release` lets
/// go. Where the pointer ends.
fn drag(rt: &mut Runtime<App>, from: u32, to: u32, release: bool) -> (f32, f32) {
    let (a, b) = (code(rt, from), code(rt, to));
    let (x0, y0) = (a.rect[0] + 1.0, a.rect[1] + a.rect[3] / 2.0);
    let (x1, y1) = (b.rect[0] + 120.0, b.rect[1] + b.rect[3] / 2.0);
    rt.pointer_move(x0, y0);
    tick(rt);
    rt.pointer_down(x0, y0);
    tick(rt);
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        rt.pointer_move(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        tick(rt);
    }
    if release {
        rt.pointer_up(x1, y1);
        settle(rt);
    }
    (x1, y1)
}

/// The story fixture with text dragged over two added lines of the first file.
fn selected() -> (Runtime<App>, u32, u32) {
    let mut rt = runtime(app(story(), true));
    let lines = added_lines(&rt, 12);
    let (a, b) = (lines[0], lines[1]);
    let _ = drag(&mut rt, a, b, true);
    (rt, a, b)
}

#[test]
fn releasing_a_text_selection_shows_the_toolbar_beside_it() {
    let (rt, a, _) = selected();
    let span = rt.state.active().span_selection().cloned().expect("a span");
    assert_eq!((span.file, span.side, span.start_line), (0, Side::New, a));
    for key in ["sel-toolbar", "sel-comment", "sel-ask", "sel-copy"] {
        assert!(live(&rt, key), "{key}");
    }
    let bar = el(&rt, "sel-toolbar").rect;
    let first = code(&rt, a).rect;
    let column = el(&rt, "diff-col").rect;
    assert!(bar[1] + bar[3] <= first[1] + 1.0, "above the first line: {bar:?} vs {first:?}");
    assert!(first[1] - (bar[1] + bar[3]) < 20.0, "next to it, not far off: {bar:?} vs {first:?}");
    assert!(
        bar[0] >= column[0] && bar[0] + bar[2] <= column[0] + column[2],
        "inside the diff column"
    );
}

#[test]
fn no_toolbar_while_the_drag_is_still_going() {
    let mut rt = runtime(app(story(), true));
    let lines = added_lines(&rt, 12);
    let (x, y) = drag(&mut rt, lines[0], lines[1], false);
    settle(&mut rt);
    assert!(!live(&rt, "sel-toolbar"));
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert!(live(&rt, "sel-toolbar"), "it shows on release");
}

#[test]
fn clearing_the_selection_or_esc_hides_the_toolbar() {
    let (mut rt, _, _) = selected();
    press(&mut rt, Key::Escape, Mods::default());
    assert!(!live(&rt, "sel-toolbar"), "Esc hides it");
    assert!(rt.state.active().span_selection().is_some(), "and keeps the selection for c / ?");

    let (mut rt, _, _) = selected();
    rt.update(|s, tx| {
        s.active_mut().set_span_selection(None);
        tx.clear_text_selection();
    });
    settle(&mut rt);
    assert!(!live(&rt, "sel-toolbar"), "a cleared selection takes it away");
}

#[test]
fn a_selection_that_fits_keeps_its_viewport_and_anchor_through_submission() {
    let (mut rt, a, b) = selected();
    let quoted = rt.state.active().span_selection().unwrap().text.clone();
    let last = code(&rt, b).rect;
    let offset = rt.state.active().scroll_offset();
    click(&mut rt, "sel-comment");
    let c = rt.state.composer.clone().expect("a composer");
    assert!(matches!(c.anchor, Anchor::Span { start_line, end_line, .. } if start_line == a && end_line == b));
    assert_eq!(c.preview, quoted, "the selected text is quoted");
    assert_eq!(rt.state.composer_ui.mode, ComposerMode::Comment);
    assert!(!live(&rt, "sel-toolbar"));
    let editor = el(&rt, "composer").rect;
    assert!(editor[1] >= last[1] + last[3], "the editor sits under the selection");
    assert_eq!(rt.state.active().scroll_offset(), offset);
    assert_eq!(rt.state.active().span_selection().unwrap().text, quoted);
    typed(&mut rt, "Unchecked amount");
    press(&mut rt, Key::Enter, ctrl());
    let t = rt.state.shared.lock().threads.last().cloned().unwrap();
    assert_eq!(t.kind, Some(ThreadKind::Comment));
    assert!(matches!(t.anchor, Anchor::Span { .. }));
    assert!(!live(&rt, "composer"));
    assert_eq!(rt.state.active().scroll_offset(), offset);
    assert_eq!(rt.state.active().span_selection().unwrap().text, quoted);
}

fn review_diff(layout: ViewLayout) -> Runtime<App> {
    let rt = super::profiles::rt_in(rain_core::keymap::Profile::Vim, layout);
    assert_eq!(
        rt.state.active().layout(0) == rain_diffview::Layout::Split,
        layout == ViewLayout::Split
    );
    rt
}

#[track_caller]
fn check_targets(rt: &mut Runtime<App>, anchor: Anchor, preview: &str) {
    for (key, mode) in [("c", ComposerMode::Comment), ("?", ComposerMode::Question)] {
        typed(rt, key);
        let c = rt.state.composer.as_ref().unwrap_or_else(|| panic!("{key}: {}", rt.state.status));
        assert_eq!((c.file, c.anchor, c.preview.as_str()), (0, anchor, preview));
        assert_eq!(rt.state.composer_ui.mode, mode);
        press(rt, Key::Escape, Mods::default());
    }
}

#[test]
fn moving_after_send_retargets_both_keys_and_keeps_the_text_to_copy() {
    for layout in [ViewLayout::Split, ViewLayout::Unified] {
        let mut rt = review_diff(layout);
        let clipboard = rune::clipboard::memory();
        rt.use_clipboard(&clipboard);
        drag(&mut rt, 2, 3, true);
        let span = rt.state.active().span_selection().unwrap().clone();
        press(&mut rt, Key::Down, Mods::default());
        typed(&mut rt, "c");
        assert_eq!(rt.state.composer.as_ref().unwrap().anchor, span.anchor(), "before sending");
        typed(&mut rt, "Check this");
        press(&mut rt, Key::Enter, ctrl());

        let r = code(&rt, 1).rect;
        rt.pointer_move(r[0] + 8.0, r[1] + r[3] / 2.0);
        settle(&mut rt);
        check_targets(&mut rt, span.anchor(), &span.text);
        press(&mut rt, Key::Down, Mods::default());
        press(&mut rt, Key::Command('c'), ctrl());
        assert_eq!(clipboard.text().as_deref().map(String::as_str), Some(span.text.as_str()));
        check_targets(&mut rt, Anchor::Line { side: Side::New, line: 4 }, "");
        drag(&mut rt, 2, 3, true);
        check_targets(&mut rt, span.anchor(), &span.text);
    }
}

#[test]
fn a_posted_visual_span_copies_without_a_pointer_selection() {
    let mut rt = review_diff(ViewLayout::Unified);
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    typed(&mut rt, "jwvec");
    typed(&mut rt, "Check");
    press(&mut rt, Key::Enter, ctrl());
    press(&mut rt, Key::Command('c'), ctrl());
    assert_eq!(clipboard.text().as_deref().map(String::as_str), Some("alpha"));
}

#[test]
fn clicking_away_after_a_question_on_lines_releases_the_posted_thread() {
    for layout in [ViewLayout::Split, ViewLayout::Unified] {
        let mut rt = review_diff(layout);
        rt.update(|s, _| s.active_mut().set_cursor(Some((0, LineRef::new(Side::New, 2)))));
        typed(&mut rt, "Vj?");
        let range = rt.state.active().selection().unwrap();
        assert_eq!(range.anchor().lines(), (2, 3));
        typed(&mut rt, "Why?");
        press(&mut rt, Key::Enter, ctrl());
        check_targets(&mut rt, range.anchor(), "");

        let r = code(&rt, 4).rect;
        let (x, y) = (r[0] + 8.0, r[1] + r[3] / 2.0);
        rt.pointer_move(x, y);
        tick(&mut rt);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        check_targets(&mut rt, Anchor::Line { side: Side::New, line: 4 }, "");
    }
}

#[test]
fn ask_still_acts_on_a_focused_finding_after_leaving_a_posted_range() {
    let mut rt = review_diff(ViewLayout::Unified);
    rt.update(|s, _| s.active_mut().set_cursor(Some((0, LineRef::new(Side::New, 2)))));
    typed(&mut rt, "Vjc");
    typed(&mut rt, "Check this");
    press(&mut rt, Key::Enter, ctrl());
    typed(&mut rt, "k");
    let range = rt.state.active().selection().unwrap();
    check_targets(&mut rt, Anchor::Line { side: Side::New, line: 2 }, "");
    typed(&mut rt, "Vj");
    check_targets(&mut rt, range.anchor(), "");
    typed(&mut rt, "c");
    typed(&mut rt, "Again");
    press(&mut rt, Key::Enter, ctrl());
    typed(&mut rt, "j");
    check_targets(&mut rt, Anchor::Line { side: Side::New, line: 4 }, "");

    let id = rain_comments::ops::add_thread(
        &mut rt.state.shared.lock(),
        "",
        "m.rs",
        Anchor::Line { side: Side::New, line: 5 },
        "Finding",
        Some("Reviewer"),
        None,
    );
    settle(&mut rt);
    rt.update(|s, tx| s.goto_thread(&id, tx));
    typed(&mut rt, "?");
    assert_eq!(rt.state.reply_to.as_ref(), Some(&id));
    assert!(rt.state.composer.is_none());
}

#[test]
fn ask_opens_question_mode_and_esc_keeps_a_draft() {
    let (mut rt, _, _) = selected();
    let span = rt.state.active().span_selection().cloned();
    let offset = rt.state.active().scroll_offset();
    click(&mut rt, "sel-ask");
    assert_eq!(rt.state.composer_ui.mode, ComposerMode::Question);
    assert!(live(&rt, "question-hint"));
    typed(&mut rt, "why here");
    press(&mut rt, Key::Escape, Mods::default());
    assert!(rt.state.composer.is_none() && !live(&rt, "composer"));
    assert_eq!(rt.state.active().scroll_offset(), offset);
    assert_eq!(rt.state.active().span_selection(), span.as_ref());
    typed(&mut rt, "?");
    assert_eq!(rt.state.composer_edit.text, "why here");
    assert_eq!(
        rt.state.shared.lock().drafts.last().map(|d| d.text.clone()).as_deref(),
        Some("why here")
    );

    let (mut rt, _, _) = selected();
    click(&mut rt, "sel-ask");
    typed(&mut rt, "Why here?");
    press(&mut rt, Key::Enter, ctrl());
    let t = rt.state.shared.lock().threads.last().cloned().unwrap();
    assert_eq!(t.kind, Some(ThreadKind::Question));
    assert_eq!(rt.state.shared.events_since(0, &[EventKind::Ask]).len(), 1);
}

#[test]
fn a_tall_selection_reveals_only_the_space_the_editor_needs() {
    use rain_diffview::{LineRange, SCROLL_KEY};

    let mut rt = super::vim::vim_rt(300);
    rt.set_viewport((900.0, 560.0), 1.0);
    settle(&mut rt);
    let range = LineRange {
        file: 0,
        start: LineRef::new(Side::New, 3),
        end: LineRef::new(Side::New, 100),
    };
    rt.update(move |s, tx| {
        let diff = s.active_mut();
        let end = diff.row_of_line(0, range.end).unwrap();
        let y = diff.row_y(end as usize);
        tx.scroll_to_y(SCROLL_KEY, y - diff.viewport_height() + 60.0);
        diff.set_selection(Some(range));
    });
    settle(&mut rt);
    let viewport = el_at(&rt, "/diff/scroll").rect;
    let bottom = viewport[1] + viewport[3];
    let initial_offset = rt.state.active().scroll_offset();
    assert!(initial_offset > 1000.0, "offset {initial_offset}, viewport {viewport:?}");
    assert!(code(&rt, 100).rect[1] > bottom - 70.0);

    typed(&mut rt, "c");
    let offset = rt.state.active().scroll_offset();
    let editor = el(&rt, "composer").rect;
    assert!(offset > initial_offset);
    assert!((editor[1] + editor[3] - bottom).abs() <= 1.0, "{editor:?} in {viewport:?}");
    let end = code(&rt, 100).rect;
    let sticky = el(&rt, "sticky").rect;
    assert!(end[1] >= sticky[1] + sticky[3]);
    assert_eq!(rt.state.active().selection(), Some(range));

    click(&mut rt, "expand-btn");
    let expanded = el(&rt, "composer").rect;
    let grown_offset = rt.state.active().scroll_offset();
    assert!((grown_offset - offset - (expanded[3] - editor[3])).abs() <= 1.0);
    assert!((expanded[1] + expanded[3] - bottom).abs() <= 1.0);
    for _ in 0..20 {
        rt.key(rune::KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
    }
    settle(&mut rt);
    let sticky = el(&rt, "sticky").rect;
    let preview = el(&rt, "composer-preview").rect;
    assert!(code(&rt, 100).rect[1] >= sticky[1] + sticky[3]);
    assert!(preview[1] + preview[3] < bottom + 1.0);
    let grown_offset = rt.state.active().scroll_offset();
    click(&mut rt, "expand-btn");
    assert_eq!(
        rt.state.active().scroll_offset(),
        grown_offset,
        "collapse keeps the reading position"
    );

    typed(&mut rt, "A draft");
    press(&mut rt, Key::Escape, Mods::default());
    assert_eq!(rt.state.active().scroll_offset(), grown_offset, "cancel keeps the reading position");
    assert_eq!(rt.state.active().selection(), Some(range));
}

#[test]
fn an_unmounted_anchor_reveals_the_editor_and_file_navigation_still_works() {
    let mut rt = super::vim::vim_rt(300);
    rt.update(|s, _| s.active_mut().set_cursor(Some((0, LineRef::new(Side::New, 260)))));
    settle(&mut rt);
    assert!(rt.state.active().scroll_offset() < 100.0);
    typed(&mut rt, "c");
    assert!(rt.state.composer.is_some(), "{}", rt.state.status);
    assert!(
        rt.state.active().scroll_offset() > 1000.0,
        "offset {}",
        rt.state.active().scroll_offset()
    );
    let editor = el(&rt, "composer").rect;
    let viewport = el_at(&rt, "/diff/scroll").rect;
    let sticky = el(&rt, "sticky").rect;
    assert!(editor[1] >= sticky[1] + sticky[3]);
    assert!(editor[1] + editor[3] <= viewport[1] + viewport[3] + 1.0);
    assert!(rt.state.active().scroll_offset() > 1000.0);

    rt.update(|s, tx| s.active_mut().scroll_to_file(0, tx));
    settle(&mut rt);
    assert_eq!(rt.state.active().scroll_offset(), 0.0);
}

#[test]
fn a_wrapped_anchor_is_measured_below_the_sticky_header() {
    let mut rt = super::vim::vim_rt(300);
    rt.set_viewport((900.0, 560.0), 1.0);
    rt.update(|s, tx| {
        let d = s.active_mut();
        d.set_wrap(true);
        d.set_cursor(Some((0, LineRef::new(Side::New, 2))));
        tx.scroll_to_y(rain_diffview::SCROLL_KEY, 100.0);
    });
    settle(&mut rt);
    let before = rt.state.active().scroll_offset();
    let code_height = code(&rt, 2).rect[3];
    assert!(code_height > rt.state.active().metrics().line);
    typed(&mut rt, "c");
    let line = code(&rt, 2).rect;
    let editor = el(&rt, "composer").rect;
    let viewport = el_at(&rt, "/diff/scroll").rect;
    assert!(rt.state.active().scroll_offset() < before);
    assert!(line[1] >= viewport[1] + rt.state.active().sticky_header_height());
    assert!(editor[1] >= line[1] + code_height);
}

#[test]
fn a_remote_reply_keeps_the_editor_still_and_send_uses_its_place() {
    use rain_comments::ops;
    use rain_diffview::SCROLL_KEY;

    let mut rt = super::vim::vim_rt(300);
    let anchor = Anchor::Line {
        side: Side::New,
        line: 100,
    };
    let [first, second] = {
        let mut session = rt.state.shared.lock();
        ["First", "Second"].map(|body| ops::add_thread(&mut session, "", "v.rs", anchor, body, None, None))
    };
    fn order(app: &App) -> Vec<&str> {
        app.active().annotations().iter().map(|a| a.id.as_str()).collect()
    }
    rt.update(move |s, tx| {
        let at = LineRef::new(Side::New, 100);
        let diff = s.active_mut();
        let row = diff.row_of_line(0, at).unwrap();
        tx.scroll_to_y(SCROLL_KEY, diff.row_y(row as usize) - diff.viewport_height() + 70.0);
        diff.set_cursor(Some((0, at)));
    });
    settle(&mut rt);
    typed(&mut rt, "c");
    let offset = rt.state.active().scroll_offset();
    let editor = el(&rt, "composer").rect;
    typed(&mut rt, "New comment");
    ops::reply(&mut rt.state.shared.lock(), &first, "A remote reply", Some("Reviewer")).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.active().scroll_offset(), offset);
    assert_eq!(el(&rt, "composer").rect, editor);

    assert_eq!(rt.state.composer_edit.text, "New comment");
    press(&mut rt, Key::Enter, ctrl());
    let sent = rt.state.shared.lock().threads.last().unwrap().id.clone();
    let card = el(&rt, &format!("a.{sent}")).rect;
    assert!(live(&rt, &format!("a.{first}")));
    assert!((card[1] - (editor[1] - 6.0)).abs() <= 1.0, "{card:?} replaces {editor:?}");
    assert_eq!(rt.state.active().scroll_offset(), offset);
    ops::reply(&mut rt.state.shared.lock(), &second, "Another reply", Some("Reviewer")).unwrap();
    settle(&mut rt);
    assert_eq!(el(&rt, &format!("a.{sent}")).rect, card);
    assert_eq!(order(&rt.state), [sent.as_str(), first.as_str(), second.as_str()]);

    typed(&mut rt, "kj");
    assert_eq!(rt.state.active().cursor(), Some((0, LineRef::new(Side::New, 100))));
    assert_eq!(order(&rt.state), [first.as_str(), second.as_str(), sent.as_str()]);
    rt.state.autosave.take();
    let dir = rt.state.session_path.as_ref().unwrap().parent().unwrap().to_owned();
    let mut reopened = App::new(rt.state.launch.clone(), Arc::default(), Some(dir), None);
    reopened.load_now();
    assert_eq!(order(&rt.state), order(&reopened));
}

#[test]
fn reordering_files_on_reload_releases_the_posted_card() {
    let mut rt = review_diff(ViewLayout::Unified);
    typed(&mut rt, "j");
    for body in ["First", "Second"] {
        typed(&mut rt, "c");
        typed(&mut rt, body);
        press(&mut rt, Key::Enter, ctrl());
    }
    let first = rt.state.mirror.threads[0].id.clone();
    assert_ne!(rt.state.diff.annotations()[0].id, first);

    let path = rt.state.launch.fixture.as_ref().unwrap();
    let patch = std::fs::read_to_string(path).unwrap();
    std::fs::write(path, patch.replace("m.rs", "a.rs") + &patch).unwrap();
    rt.state.load_now();
    settle(&mut rt);
    let top = &rt.state.diff.annotations()[0];
    assert_eq!(top.file, 1);
    assert_eq!(top.id, first);
}

#[test]
fn copy_puts_the_selection_on_the_clipboard() {
    let (mut rt, _, _) = selected();
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    let want = rt.state.active().span_selection().unwrap().text.clone();
    click(&mut rt, "sel-copy");
    assert_eq!(clipboard.text().as_deref().map(String::as_str), Some(want.as_str()));
}

#[test]
fn keys_still_open_the_inline_composer_on_a_selection() {
    for key in ["c", "?"] {
        let (mut rt, a, _) = selected();
        typed(&mut rt, key);
        let c = rt.state.composer.clone().expect("a composer");
        assert!(matches!(c.anchor, Anchor::Span { start_line, .. } if start_line == a));
        assert!(!rt.state.composer_ui.expanded, "{key} opens compact");
        assert!(live(&rt, "composer"), "{key}: under the line");
        assert!(!live(&rt, "overlay-composer"));
    }
}

#[test]
fn a_span_draft_resumes_from_its_button_or_gutter_after_the_selection_is_lost() {
    let (mut rt, first, _) = selected();
    let span = rt.state.active().span_selection().unwrap().clone();
    typed(&mut rt, "?Why both lines?");
    press(&mut rt, Key::Escape, Mods::NONE);

    let [x, y, _, h] = code(&rt, first).rect;
    rt.pointer_down(x + 8.0, y + h / 2.0);
    rt.pointer_up(x + 8.0, y + h / 2.0);
    settle(&mut rt);
    assert!(rt.state.active().span_selection().is_none());
    typed(&mut rt, "c");
    assert_eq!(
        rt.state.composer.as_ref().unwrap().anchor,
        Anchor::Line {
            side: Side::New,
            line: first
        }
    );
    assert!(rt.state.composer_edit.text.is_empty());
    press(&mut rt, Key::Escape, Mods::NONE);

    let check_resumed = |rt: &Runtime<App>| {
        let c = rt.state.composer.as_ref().unwrap();
        assert_eq!((c.file, c.anchor, &c.preview), (0, span.anchor(), &span.text));
        assert_eq!(rt.state.composer_ui.mode, ComposerMode::Question);
        assert_eq!(rt.state.composer_edit.text, "Why both lines?");
        assert!(!live(rt, "draft"));
    };
    click(&mut rt, "resume-draft");
    check_resumed(&rt);
    press(&mut rt, Key::Escape, Mods::NONE);

    assert!(tab_to(&mut rt, "resume-draft-gutter"), "Tab reaches the draft's gutter mark");
    press(&mut rt, Key::Enter, Mods::NONE);
    check_resumed(&rt);
}

#[test]
fn a_line_range_shows_the_toolbar_at_its_last_row() {
    let mut rt = runtime(app(story(), true));
    let lines = added_lines(&rt, 12);
    let (a, b) = (lines[0], lines[1]);
    rt.update(move |s, tx| {
        let range = rain_diffview::LineRange {
            file: 0,
            start: LineRef::new(Side::New, a),
            end: LineRef::new(Side::New, b),
        };
        s.active_mut().set_selection(Some(range));
        s.lines_selected(Some(range));
        let _ = tx;
    });
    settle(&mut rt);
    assert!(live(&rt, "sel-toolbar"));
    let bar = el(&rt, "sel-toolbar").rect;
    let last = code(&rt, b).rect;
    let a = rt.state.active();
    let key = a
        .row_of_line(0, LineRef::new(Side::New, b))
        .and_then(|r| a.row_key(r as usize))
        .unwrap();
    let row = el(&rt, &key).rect;
    assert!(
        bar[1] >= last[1] + last[3] && bar[1] - (last[1] + last[3]) < 20.0,
        "under the last row: {bar:?} vs {last:?}"
    );
    let half = rt.state.active().layout(0) == rain_diffview::Layout::Split;
    let side_left = row[0] + if half { row[2] / 2.0 } else { 0.0 };
    assert!(
        bar[0] >= side_left && bar[0] < last[0],
        "by the selected side's line numbers, not the row's far end: {bar:?} in {row:?}, code at {last:?}"
    );
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    let want = rt.state.active().selected_text().expect("the lines' text");
    click(&mut rt, "sel-copy");
    assert_eq!(clipboard.text().as_deref().map(String::as_str), Some(want.as_str()));
}

#[test]
fn a_narrow_editor_keeps_cancel_and_send_together_inside_the_card() {
    let mut a = app(story(), true);
    shell_scene("selection-composer")(&mut a);
    let rt = sized_runtime(a, (560., 640.));
    let card = el(&rt, "composer").rect;
    let cancel = el(&rt, "cancel-btn").rect;
    let send = el(&rt, "send-btn").rect;
    assert_eq!(cancel[1], send[1]);
    assert!(cancel[0] >= card[0] && send[0] + send[2] <= card[0] + card[2]);
}

#[test]
fn selection_scenes_show_their_surface_inside_the_window_at_both_sizes() {
    for (name, want) in [
        ("selection-toolbar", "sel-toolbar"),
        ("selection-composer", "composer"),
        ("context-menu", "diff-menu-menu"),
    ] {
        for size in [(1366.0, 768.0), (1920.0, 1080.0)] {
            let mut a = app(story(), true);
            crate::tests::shell_scene(name)(&mut a);
            let mut rt = sized_runtime(a, size);
            settle(&mut rt);
            assert!(live(&rt, want), "{name} at {size:?} shows {want}");
            let r = el(&rt, want).rect;
            assert!(
                r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= size.0 && r[1] + r[3] <= size.1,
                "{name} at {size:?}: {want} {r:?} inside the window"
            );
            if name == "selection-toolbar" {
                let column = el(&rt, "diff-col").rect;
                assert!(
                    r[0] >= column[0] && r[0] + r[2] <= column[0] + column[2],
                    "{size:?}: in the diff column"
                );
                let sel = rt.state.active().span_selection().cloned().expect("the scene selects text");
                assert!(!sel.text.trim().is_empty());
            }
        }
    }
}

/// Right-clicks new line `n` of the first file.
fn right_click(rt: &mut Runtime<App>, n: u32) {
    let r = code(rt, n).rect;
    let (x, y) = (r[0] + 20.0, r[1] + r[3] / 2.0);
    rt.pointer_move(x, y);
    tick(rt);
    rt.secondary_down(x, y);
    rt.secondary_up(x, y);
    settle(rt);
}

fn menu_item(rt: &Runtime<App>, label: &str) -> String {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.role == "menuitem" && e.label.as_deref() == Some(label))
        .and_then(|e| e.key)
        .unwrap_or_else(|| panic!("no menu item {label}"))
}

#[test]
fn the_right_click_menu_runs_what_the_keys_run_on_the_clicked_line() {
    let mut rt = runtime(app(story(), true));
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    let n = added_lines(&rt, 1)[1];
    right_click(&mut rt, n);
    assert!(live(&rt, "diff-menu-menu"), "the menu opens");
    let key = menu_item(&rt, "Copy location");
    click(&mut rt, &key);
    assert!(!live(&rt, "diff-menu-menu"), "an item closes it");
    let want = format!("{}:{n}", rt.state.keys[0]);
    assert_eq!(
        clipboard.text().as_deref().map(String::as_str),
        Some(want.as_str()),
        "what Shift+Y copies"
    );

    let was = rt.state.is_viewed(0);
    right_click(&mut rt, n);
    let key = menu_item(&rt, "Toggle viewed");
    click(&mut rt, &key);
    assert_eq!(rt.state.is_viewed(0), !was, "what v does");
    // Viewed folds the file and brings the next one up; unmark it and go back so its lines are
    // there to click again.
    if rt.state.is_viewed(0) {
        assert!(rt.state.active().collapsed(0), "viewed folds the file");
        rt.update(|s, tx| {
            s.set_viewed(0, false);
            s.active_mut().scroll_to_file(0, tx);
        });
        for _ in 0..3 {
            settle(&mut rt);
        }
    }

    right_click(&mut rt, n);
    let key = menu_item(&rt, &format!("Comment on line {n}"));
    click(&mut rt, &key);
    let c = rt.state.composer.clone().expect("a composer");
    assert_eq!(
        c.anchor,
        Anchor::Line { side: Side::New, line: n },
        "on the clicked line, as c on it"
    );
    assert_eq!(rt.state.composer_ui.mode, ComposerMode::Comment);
    assert!(live(&rt, "composer"), "under the clicked line");
}

#[test]
fn with_a_selection_the_menu_acts_on_it() {
    let (mut rt, a, b) = selected();
    let quoted = rt.state.active().span_selection().unwrap().text.clone();
    right_click(&mut rt, b);
    let key = menu_item(&rt, "Ask about selection");
    click(&mut rt, &key);
    let c = rt.state.composer.clone().expect("a composer");
    assert!(matches!(c.anchor, Anchor::Span { start_line, .. } if start_line == a));
    assert_eq!(c.preview, quoted);
    assert_eq!(rt.state.composer_ui.mode, ComposerMode::Question);
}

#[test]
fn the_gutter_question_mark_asks_about_its_line_in_both_layouts() {
    for size in [(1600.0, 1000.0), (1000.0, 900.0)] {
        let mut rt = sized_runtime(app(story(), true), size);
        let n = added_lines(&rt, 12)[0];
        let c = code(&rt, n).rect;
        rt.pointer_move(c[0] + 30.0, c[1] + c[3] / 2.0);
        settle(&mut rt);
        let row = {
            let a = rt.state.active();
            a.row_of_line(0, LineRef::new(Side::New, n))
                .and_then(|r| a.row_key(r as usize))
                .unwrap()
        };
        let ask = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("ask") && e.path.contains(&format!("/{row}/")))
            .unwrap_or_else(|| panic!("{size:?}: the hovered line shows ?"));
        let (x, y) = (ask.rect[0] + ask.rect[2] / 2.0, ask.rect[1] + ask.rect[3] / 2.0);
        rt.pointer_move(x, y);
        tick(&mut rt);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        let composer = rt
            .state
            .composer
            .clone()
            .unwrap_or_else(|| panic!("{size:?}: ? opens the composer"));
        assert_eq!(composer.anchor, Anchor::Line { side: Side::New, line: n }, "{size:?}");
        assert_eq!(rt.state.composer_ui.mode, ComposerMode::Question, "{size:?}");
        assert!(
            live(&rt, "composer") && !live(&rt, "sel-toolbar"),
            "{size:?}: under the line, no toolbar"
        );
        assert!(
            rt.state.active().selection().is_none(),
            "{size:?}: the line number under ? was not pressed"
        );
    }
}

#[test]
fn a_text_selection_outlives_the_cursor_moving_over_the_other_side() {
    let mut rt = runtime(app(story(), true));
    rt.update(|s, _| {
        s.set_layout(crate::settings::ViewLayout::Unified);
        s.set_profile(rain_core::keymap::Profile::Vim);
    });
    settle(&mut rt);
    let (g, i) = (0..rt.state.diff.files().len())
        .find_map(|g| {
            let f = &rt.state.diff.files()[g];
            f.lines
                .windows(3)
                .position(|w| w[0].kind == LineKind::Removed && w[1].kind == LineKind::Added && w[2].kind == LineKind::Added)
                .map(|i| (g, i))
        })
        .expect("a removed line over two added ones");
    let f = rt.state.diff.files()[g].clone();
    let (old, new) = (f.lines[i].old, f.lines[i + 1].new);
    let local = (0..rt.state.active().files().len()).find(|&l| rt.state.global(l) == g).unwrap();
    rt.update(move |s, tx| s.active_mut().scroll_to_line(local, LineRef::new(Side::Old, old), tx));
    settle(&mut rt);
    let text_rect = |rt: &Runtime<App>, side: Side, n: u32| {
        let a = rt.state.active();
        let row = a
            .row_of_line(local, LineRef::new(side, n))
            .and_then(|r| a.row_key(r as usize))
            .unwrap();
        let end = format!("/{row}/code/text");
        el_at(rt, &end).rect
    };
    let (from, to) = (text_rect(&rt, Side::New, new + 1), text_rect(&rt, Side::Old, old));
    let (x0, y0, x1, y1) = (from[0] + 120.0, from[1] + from[3] / 2.0, to[0] + 1.0, to[1] + to[3] / 2.0);
    rt.pointer_move(x0, y0);
    tick(&mut rt);
    rt.pointer_down(x0, y0);
    tick(&mut rt);
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        rt.pointer_move(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        tick(&mut rt);
    }
    rt.pointer_up(x1, y1);
    settle(&mut rt);
    let held = |rt: &Runtime<App>| {
        (
            rt.state.active().span_selection().map(|s| (s.side, s.start_line, s.end_line)),
            rt.selected_text(),
        )
    };
    let want = held(&rt);
    assert_eq!(want.0, Some((Side::New, new, new + 1)), "the two added lines");
    for k in [Key::Up, Key::Up, Key::Down, Key::Down, Key::Down, Key::Text("k".into())] {
        press(&mut rt, k.clone(), Mods::default());
        assert_eq!(held(&rt), want, "after {k:?} the selection holds");
    }
}

fn el_at(rt: &Runtime<App>, path_end: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.path.ends_with(path_end))
        .unwrap_or_else(|| panic!("no element at {path_end}"))
}

#[test]
fn a_text_selection_outlives_the_pointer_hovering_the_other_sides_lines_inside_it() {
    let mut rt = runtime(app(story(), true));
    rt.update(|s, _| s.set_layout(crate::settings::ViewLayout::Unified));
    settle(&mut rt);
    let (g, i, j) = (0..rt.state.diff.files().len())
        .find_map(|g| {
            let f = &rt.state.diff.files()[g];
            let i = f
                .lines
                .windows(2)
                .position(|w| w[0].kind == LineKind::Removed && w[1].kind == LineKind::Added)?;
            let j = (i + 1..f.lines.len()).find(|&j| f.lines[j].kind == LineKind::Context)?;
            Some((g, i, j))
        })
        .expect("a removed line, added lines, then context");
    let f = rt.state.diff.files()[g].clone();
    let (old, ctx) = (f.lines[i].old, f.lines[j].new);
    let added: Vec<u32> = f.lines[i + 1..j]
        .iter()
        .filter(|l| l.kind == LineKind::Added)
        .map(|l| l.new)
        .collect();
    let local = (0..rt.state.active().files().len()).find(|&l| rt.state.global(l) == g).unwrap();
    rt.update(move |s, tx| s.active_mut().scroll_to_line(local, LineRef::new(Side::Old, old), tx));
    settle(&mut rt);
    let row = |rt: &Runtime<App>, side: Side, n: u32| {
        let a = rt.state.active();
        let key = a
            .row_of_line(local, LineRef::new(side, n))
            .and_then(|r| a.row_key(r as usize))
            .unwrap();
        el(rt, &key).rect
    };
    let (a, b) = (row(&rt, Side::Old, old), row(&rt, Side::New, ctx));
    let (x0, y0, x1, y1) = (a[0] + 160.0, a[1] + a[3] / 2.0, b[0] + 300.0, b[1] + b[3] / 2.0);
    rt.pointer_move(x0, y0);
    tick(&mut rt);
    rt.pointer_down(x0, y0);
    tick(&mut rt);
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        rt.pointer_move(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        tick(&mut rt);
    }
    rt.pointer_up(x1, y1);
    settle(&mut rt);
    let held = |rt: &Runtime<App>| {
        (
            rt.state.active().span_selection().map(|s| (s.side, s.start_line, s.end_line)),
            rt.selected_text(),
        )
    };
    let want = held(&rt);
    assert!(want.1.is_some(), "the drag selected text");
    for n in added {
        let r = row(&rt, Side::New, n);
        rt.pointer_move(r[0] + 300.0, r[1] + r[3] / 2.0);
        settle(&mut rt);
        assert_eq!(held(&rt), want, "hovering added line {n} keeps the selection");
    }
    press(&mut rt, Key::Down, Mods::default());
    assert_eq!(held(&rt), want, "and so does a cursor key after");
}

#[test]
fn a_file_header_redraws_when_its_viewed_mark_or_menu_changes_elsewhere() {
    let mut rt = runtime(app(story(), true));
    let g = rt.state.global(0);
    let viewed = format!("viewed-{g}");
    let off = el(&rt, &viewed).fill;
    press(&mut rt, Key::Text("j".into()), Mods::default());
    rt.update(move |s, _| s.set_viewed(g, true));
    settle(&mut rt);
    let on = el(&rt, &viewed).fill;
    assert_ne!(on, off, "marked from outside the header, it shows the success tint");
    rt.update(move |s, _| s.set_viewed(g, false));
    settle(&mut rt);
    assert_eq!(el(&rt, &viewed).fill, off, "and unmarked, it goes back");
    let more = format!("file-more-{g}");
    assert_eq!(el(&rt, &more).expanded, Some(false));
    rt.update(move |s, _| s.menus.file = Some(g));
    settle(&mut rt);
    assert_eq!(el(&rt, &more).expanded, Some(true), "its menu shows open");
}
