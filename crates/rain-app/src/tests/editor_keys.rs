use rain_comments::{CardAction, ComposerMode};
use rune::{Ime, KeyPlatform, TextEdit, Tx};

use super::*;

type Field = fn(&App) -> &TextEdit;
type OpenField = fn(&mut App, &mut Tx);

fn key(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    rt.frame(0.0);
}

fn exercise(rt: &mut Runtime<App>, name: &str, field: Field, multiline: bool) {
    const LINE: &str = "e\u{301}lan bravo";
    let text = if multiline { "e\u{301}lan bravo\ntail" } else { LINE };
    let diff_cursor = rt.state.active().cursor();
    let diff_byte = rt.state.active().cursor_byte();
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    for platform in [KeyPlatform::Mac, KeyPlatform::Windows] {
        rt.set_key_platform(platform);
        let mac = platform == KeyPlatform::Mac;
        let primary = if platform == KeyPlatform::current() {
            ctrl()
        } else if mac {
            Mods::LOGO
        } else {
            Mods::CTRL
        };
        let word = if mac { Mods::ALT } else { primary };
        let where_ = format!("{name} {platform:?}");
        assert!(field(&rt.state).focused, "{where_}");

        key(rt, Key::Command('a'), primary);
        key(rt, Key::Text(LINE.into()), Mods::NONE);
        if multiline {
            key(rt, Key::Enter, Mods::NONE);
            key(rt, Key::Text("tail".into()), Mods::NONE);
        }
        assert_eq!(field(&rt.state).text, text, "{where_}");
        let start = if mac { Key::Up } else { Key::Home };
        let end = if mac { Key::Down } else { Key::End };
        key(rt, start.clone(), primary.union(Mods::SHIFT));
        key(rt, Key::Command('c'), primary);
        assert_eq!(
            clipboard.text().as_deref().map(String::as_str),
            Some(text),
            "{where_}: select to document start"
        );
        key(rt, start.clone(), primary);
        key(rt, Key::Right, word.union(Mods::SHIFT));
        key(rt, Key::Command('c'), primary);
        let selected = if mac { "e\u{301}lan" } else { "e\u{301}lan " };
        assert_eq!(
            clipboard.text().as_deref().map(String::as_str),
            Some(selected),
            "{where_}: select one word"
        );

        key(rt, Key::Right, Mods::NONE);
        let (line_end, line_mod) = if mac { (Key::Right, primary) } else { (Key::End, Mods::NONE) };
        key(rt, line_end, line_mod);
        assert_eq!(field(&rt.state).range(), (LINE.len(), LINE.len()), "{where_}: line end");
        key(rt, Key::Backspace, word);
        let shorter = if multiline { "e\u{301}lan \ntail" } else { "e\u{301}lan " };
        assert_eq!(field(&rt.state).text, shorter, "{where_}: delete one word backwards");
        key(rt, Key::Command('z'), primary);
        assert_eq!(field(&rt.state).text, text, "{where_}: undo word deletion");

        key(rt, start, primary);
        key(rt, Key::Delete, word);
        let rest = match (mac, multiline) {
            (true, true) => " bravo\ntail",
            (true, false) => " bravo",
            (false, true) => "bravo\ntail",
            (false, false) => "bravo",
        };
        assert_eq!(field(&rt.state).text, rest, "{where_}: delete one word forwards");
        key(rt, Key::Command('z'), primary);
        key(rt, end, primary);
        assert_eq!(field(&rt.state).range(), (text.len(), text.len()), "{where_}: document end");
        assert_eq!(rt.state.active().cursor(), diff_cursor, "{where_}: diff cursor");
        assert_eq!(rt.state.active().cursor_byte(), diff_byte, "{where_}: diff byte");
    }
}

#[test]
fn focused_queries_use_platform_editor_keys() {
    let controls: [(&str, OpenField, Field); 5] = [
        ("Find", |s, _| s.open_find(), |s| &s.find.edit),
        ("Picker", App::open_picker, |s| &s.picker.edit),
        ("Palette", |s, _| s.open_palette(), |s| &s.palette.edit),
        ("Shortcuts", |s, _| s.open_shortcuts(), |s| &s.shortcuts.search),
        ("File filter", App::filter_files, |s| &s.tree.filter_edit),
    ];
    for (name, open, field) in controls {
        let mut rt = runtime(app(story(), false));
        rt.update(open);
        settle(&mut rt);
        exercise(&mut rt, name, field, false);
    }
}

#[test]
fn focused_composers_and_summary_use_platform_editor_keys() {
    let mut rt = composer::on_a_line();
    typed(&mut rt, "c");
    exercise(&mut rt, "Comment", |s| &s.composer_edit, true);
    rt.ime(Ime::Preedit("ka".into(), None, Vec::new()));
    rt.frame(0.0);
    assert_eq!(rt.focused_preedit().map(|(text, _)| text), Some("ka"));
    key(&mut rt, Key::Enter, Mods::NONE);
    rt.ime(Ime::Commit("か".into()));
    rt.frame(0.0);
    assert_eq!(rt.state.composer_edit.text, "e\u{301}lan bravo\ntailか");

    let (mut rt, id, _) = conversation::two_comments();
    rt.update(move |s, tx| s.card_action(&id, CardAction::OpenReply, tx));
    settle(&mut rt);
    exercise(&mut rt, "Reply", |s| &s.reply_edit, true);

    let mut rt = brief::with_brief(false);
    rt.update(|s, _| s.comment_on_section("how.2", None, ComposerMode::Comment));
    settle(&mut rt);
    exercise(&mut rt, "Brief comment", |s| &s.brief.edit, true);

    let mut rt = runtime(app(story(), false));
    rt.update(|s, tx| {
        s.open_finish();
        tx.focus("finish-summary", false);
    });
    settle(&mut rt);
    if !rt.state.review.summary.focused {
        click(&mut rt, "finish-summary");
    }
    exercise(&mut rt, "Finish summary", |s| &s.review.summary, true);
    rt.set_key_platform(KeyPlatform::current());
    rt.update(|s, _| s.set_verdict(rain_core::Verdict::Comment));
    key(&mut rt, Key::Enter, ctrl());
    assert!(!rt.state.layout.is_open(crate::app::Overlay::Finish));
    assert_eq!(rt.state.mirror.rounds.last().unwrap().summary, "e\u{301}lan bravo\ntail");
}

#[test]
fn focused_verification_fields_use_platform_editor_keys() {
    let mut rt = verify::opened();
    rt.update(|s, _| s.verify_card.add.focused = true);
    settle(&mut rt);
    exercise(&mut rt, "Add verification", |s| &s.verify_card.add, false);
    rt.update(|s, _| {
        s.verify_card.add.focused = false;
        let item = s.verify_items().remove(0);
        s.start_verify_edit(item.of, &item.text);
    });
    settle(&mut rt);
    exercise(&mut rt, "Edit verification", |s| &s.verify_card.edit, false);
}
