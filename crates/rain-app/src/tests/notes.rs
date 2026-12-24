use rain_comments::{add_notes, remove_note};
use rain_core::{Anchor, Note, NoteKind, Side};
use rain_diffview::LineRef;
use rune::{ElementInfo, Key, Mods, Runtime};

use super::*;

const VOUCHER: &str = "server/src/Data/Voucher.cs";

fn note(kind: NoteKind, path: &str, anchor: Option<Anchor>, body: &str) -> Note {
    Note {
        kind,
        file_path: path.into(),
        anchor,
        body: body.into(),
        author: Some("claude".into()),
        ..Note::default()
    }
}

/// Adds notes through the shared session as the HTTP routes do; returns their ids.
fn push(rt: &mut Runtime<App>, notes: Vec<Note>) -> Vec<String> {
    let ids = {
        let mut s = rt.state.shared.lock();
        add_notes(&mut s, notes, "", false).ids
    };
    rt.state.shared.notify();
    settle(rt);
    ids
}

fn live(rt: &Runtime<App>, key: &str) -> Option<ElementInfo> {
    rt.elements().into_iter().find(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn goto(rt: &mut Runtime<App>, key: &str, line: Option<u32>) {
    let k = key.to_owned();
    rt.update(move |s, tx| {
        let g = s.index_of(&k).unwrap();
        match line {
            Some(n) => s.goto_line(g, LineRef::new(Side::New, n), tx),
            None => s.goto_file(g, tx),
        }
    });
    settle(rt);
}

fn three(rt: &mut Runtime<App>) -> Vec<String> {
    push(
        rt,
        vec![
            note(NoteKind::Story, "", None, "Adds **vouchers** to accounts."),
            note(NoteKind::File, VOUCHER, None, "New entity for one voucher row."),
            note(
                NoteKind::Line,
                VOUCHER,
                Some(Anchor::Line { side: Side::New, line: 9 }),
                "Amount is stored in cents.",
            ),
        ],
    )
}

#[test]
fn story_file_and_line_notes_render_where_they_belong() {
    let mut rt = runtime(app(story(), true));
    let ids = three(&mut rt);
    assert_eq!(ids.len(), 3);
    assert_eq!(rt.state.status, "Note added");

    rt.update(|s, _| s.set_reader_tab(crate::app::ReaderTab::Overview));
    settle(&mut rt);
    let story = live(&rt, &format!("note-{}", ids[0])).expect("story card on the Overview");
    assert!(story.path.contains("overview"), "{}", story.path);
    assert_eq!(story.label.as_deref(), Some("Note"));

    goto(&mut rt, VOUCHER, None);
    let file = live(&rt, &format!("note-{}", ids[1])).expect("file card");
    let g = rt.state.index_of(VOUCHER).unwrap();
    assert!(file.path.contains(&format!("file-notes-{g}")), "{}", file.path);

    assert!(rt.state.diff.annotations().iter().any(|a| a.id == format!("note:{}", ids[2])));
    goto(&mut rt, VOUCHER, Some(9));
    let line = live(&rt, &format!("note-{}", ids[2])).expect("line note row");
    assert!(!line.path.contains("overview"), "{}", line.path);
    assert_eq!(file.rect[2], line.rect[2], "file and line notes share the same reading width");

    rt.update(|s, _| s.settings.annotation_width = Some(730.0));
    settle(&mut rt);
    for id in &ids[1..] {
        assert_eq!(live(&rt, &format!("note-{id}")).unwrap().rect[2], 730.0);
    }
    rt.set_viewport((700.0, 1000.0), 1.0);
    settle(&mut rt);
    goto(&mut rt, VOUCHER, Some(9));
    assert!(live(&rt, &format!("note-{}", ids[2])).unwrap().rect[2] < 700.0);
    assert_eq!(rt.state.settings.annotation_width, Some(730.0));
}

#[test]
fn overview_intent_notes_still_render_inline_with_their_label() {
    let mut rt = runtime(app(story(), true));
    goto(&mut rt, "server/src/Api/VouchersController.cs", Some(22));
    let n = live(&rt, "note-overview:record-before-refresh").expect("intent note row");
    assert_eq!(n.label.as_deref(), Some("Intent"));
    assert!(rt.state.mirror.notes.is_empty(), "overview notes are never stored");
}

#[test]
fn annotation_width_drag_rewraps_rows_and_saves_only_on_release() {
    let mut rt = super::vim::vim_rt(30_000);
    let path = rt.state.settings_path.clone().unwrap();
    let [first, second] = {
        let mut session = rt.state.shared.lock();
        let body = "The loop groups each item's changes before writing them to the output. ".repeat(11);
        [4, 5].map(|line| {
            rain_comments::ops::add_thread(
                &mut session,
                "",
                "v.rs",
                Anchor::Line { side: Side::New, line },
                &body,
                Some("Reviewer"),
                None,
            )
        })
    };
    rt.state.shared.notify();
    goto(&mut rt, "v.rs", Some(4));
    let card = |rt: &Runtime<App>, id: &str| {
        live(rt, &format!("thread-{id}"))
            .unwrap_or_else(|| panic!("missing {id}: {:?}", rt.state.active().annotations()))
            .rect
    };
    let grip = |rt: &Runtime<App>| {
        let annotation = format!("/a.{first}/");
        let r = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("annotation-grip") && e.path.contains(&annotation))
            .expect("inline resize grip");
        assert_eq!(r.role, "separator");
        (r.rect[0] + r.rect[2] / 2.0, r.rect[1] + r.rect[3] / 2.0)
    };
    let before = card(&rt, &first);
    assert_eq!(before[2], 41.0 * crate::theme::TYPE.body.size);
    let (x, y) = grip(&rt);
    assert!(x > before[0] + before[2], "the grip leaves card content available");
    let disk = std::fs::read(&path).unwrap();
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    let counts = super::counts::counted(&mut rt, |rt| {
        for dx in [60.0, 120.0, 180.0] {
            rt.pointer_move(x + dx, y);
            rt.frame(1.0 / 60.0);
        }
    });
    assert_eq!((counts.layouts, counts.rekeys), (0, 0), "{counts:?}");
    assert!(counts.line_rows <= 8, "{counts:?}");
    println!("three drag frames: {counts:?}");
    let wide = card(&rt, &first);
    assert_eq!(wide[2], before[2] + 180.0);
    assert!(wide[3] < before[3], "wrapped lines get shorter");
    let below = card(&rt, &second);
    assert!(below[1] >= wide[1] + wide[3], "cards must not overlap");
    assert_eq!(rt.state.settings.annotation_width, None);
    assert_eq!(std::fs::read(&path).unwrap(), disk);
    rt.pointer_up(x + 180.0, y);
    settle(&mut rt);
    assert_eq!(crate::settings::Settings::load(&path).annotation_width, Some(wide[2]));
    assert_eq!(card(&rt, &second)[2], wide[2]);
    let mut reopened = App::new(rt.state.launch.clone(), Default::default(), None, Some(path.clone()));
    reopened.load_now();
    let mut reopened = runtime(reopened);
    goto(&mut reopened, "v.rs", Some(4));
    typed(&mut reopened, "c");
    assert_eq!(live(&reopened, "composer").unwrap().rect[2], wide[2]);
    let (gx, gy) = reopened.find("annotation-grip").unwrap();
    reopened.pointer_down(gx, gy);
    reopened.frame(1.0 / 60.0);
    reopened.pointer_move(gx + 24.0, gy);
    reopened.frame(1.0 / 60.0);
    assert_eq!(live(&reopened, "composer").unwrap().rect[2], wide[2] + 24.0);
    press(&mut reopened, Key::Escape, Mods::default());
    typed(&mut reopened, "A new comment");
    assert_eq!(reopened.state.composer_edit.text, "A new comment");

    let (x, y) = grip(&rt);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(x - 360.0, y);
    rt.frame(1.0 / 60.0);
    let narrow = card(&rt, &first);
    assert_eq!(narrow[2], wide[2] - 360.0);
    assert!(narrow[3] > before[3], "shrinking grows the measured row");
    assert!(card(&rt, &second)[1] >= narrow[1] + narrow[3]);
    press(&mut rt, Key::Escape, Mods::default());
    assert_eq!(card(&rt, &first), wide);
    assert_eq!(crate::settings::Settings::load(&path).annotation_width, Some(wide[2]));

    settle(&mut rt);
    let (x, y) = grip(&rt);
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert_eq!(card(&rt, &first)[2], before[2]);
    assert_eq!(crate::settings::Settings::load(&path).annotation_width, None);
    let idle = super::counts::idle_counts(&mut rt, 60);
    idle.at_most(
        super::counts::Counts {
            allocs: 360,
            ..Default::default()
        },
        "idle with resized cards",
    );
}

#[test]
fn annotation_width_in_split_fits_each_pane_and_intent_matches_the_comment() {
    const FILE: &str = "server/src/Api/VouchersController.cs";
    const INTENT: &str = "note-overview:record-before-refresh";
    let mut rt = sized_runtime(app(story(), true), (2000.0, 1000.0));
    let id = rain_comments::ops::add_thread(
        &mut rt.state.shared.lock(),
        "server",
        "src/Api/VouchersController.cs",
        Anchor::Line { side: Side::New, line: 22 },
        "An inline comment with an Intent note beside it.",
        None,
        None,
    );
    rt.state.shared.notify();
    goto(&mut rt, FILE, Some(22));
    let f = rt.state.index_of(FILE).unwrap();
    assert_eq!(rt.state.active().layout(rt.state.local(f).unwrap()), rain_diffview::Layout::Split);
    let width = |rt: &Runtime<App>| live(rt, INTENT).unwrap().rect[2];
    let default = width(&rt);
    assert_eq!(default, 41.0 * crate::theme::TYPE.body.size);
    let matches = |rt: &Runtime<App>| assert_eq!(live(rt, &format!("thread-{id}")).unwrap().rect[2], width(rt));
    matches(&rt);
    assert!(tab_to(&mut rt, "annotation-grip"));
    for _ in 0..4 {
        press(&mut rt, Key::Right, Mods::default());
    }
    let wide = width(&rt);
    assert!(wide > default);
    matches(&rt);

    rt.set_viewport((1600.0, 1000.0), 1.0);
    settle(&mut rt);
    goto(&mut rt, FILE, Some(22));
    assert_eq!(rt.state.active().layout(rt.state.local(f).unwrap()), rain_diffview::Layout::Split);
    let fitted = width(&rt);
    assert!(fitted < wide);
    matches(&rt);
    assert_eq!(rt.state.settings.annotation_width, Some(wide));
    let (x, y) = rt.find("annotation-grip").unwrap();
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(x - 40.0, y);
    rt.frame(1.0 / 60.0);
    assert!((width(&rt) - (fitted - 40.0)).abs() <= 1.0);
    press(&mut rt, Key::Escape, Mods::default());

    rt.update(|s, _| s.set_layout(crate::settings::ViewLayout::Unified));
    goto(&mut rt, FILE, Some(22));
    assert_eq!(width(&rt), wide);
    matches(&rt);

    rt.set_viewport((620.0, 1000.0), 1.0);
    goto(&mut rt, FILE, Some(22));
    rt.update(|_, tx| tx.focus("annotation-grip", true));
    press(&mut rt, Key::Enter, Mods::default());
    assert_eq!(rt.state.settings.annotation_width, None);
    assert!(width(&rt) < default);
    matches(&rt);
}

#[test]
fn a_long_note_clips_and_show_all_expands_it() {
    let mut rt = runtime(app(story(), true));
    let soft = numbered(12, |i| format!("Line {i} of one paragraph."));
    let list = numbered(12, |i| format!("- Step {i} of the reasoning."));
    let ids = push(
        &mut rt,
        vec![
            note(NoteKind::File, VOUCHER, None, &soft),
            note(NoteKind::File, VOUCHER, None, &list),
        ],
    );
    goto(&mut rt, VOUCHER, None);
    assert!(live(&rt, &format!("note-{}", ids[0])).is_some());
    assert!(
        live(&rt, &format!("note-more-{}", ids[0])).is_none(),
        "a soft-wrapped paragraph draws a few lines and needs no toggle"
    );
    let ids = [ids[1].clone()];
    let more = format!("note-more-{}", ids[0]);
    let height = |rt: &Runtime<App>| {
        let card = live(rt, &format!("note-{}", ids[0])).unwrap();
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("note-body") && e.path.starts_with(&card.path))
            .unwrap()
            .rect[3]
    };
    let clipped = height(&rt);
    let button = live(&rt, &more).expect("Show all");
    assert_eq!(button.label.as_deref(), Some("Show all"));
    click(&mut rt, &more);
    assert!(rt.state.note_expanded(&ids[0]));
    assert_eq!(live(&rt, &more).unwrap().label.as_deref(), Some("Show less"));
    assert!(height(&rt) > clipped + 20.0, "{} vs {clipped}", height(&rt));
}

#[test]
fn removing_a_note_removes_its_card_without_reload() {
    let mut rt = runtime(app(story(), true));
    let ids = three(&mut rt);
    goto(&mut rt, VOUCHER, Some(9));
    assert!(live(&rt, &format!("note-{}", ids[2])).is_some());
    for id in &ids {
        assert!(remove_note(&mut rt.state.shared.lock(), id));
    }
    rt.state.shared.notify();
    settle(&mut rt);
    assert_eq!(rt.state.status, "Note removed");
    for id in &ids {
        assert!(live(&rt, &format!("note-{id}")).is_none(), "{id}");
    }
    assert!(
        !rt.state
            .diff
            .annotations()
            .iter()
            .any(|a| ids.iter().any(|id| a.id == format!("note:{id}")))
    );
}

#[test]
fn notes_stay_out_of_the_comment_export() {
    let mut rt = runtime(app(story(), true));
    {
        let mut s = rt.state.shared.lock();
        rain_comments::ops::add_thread(
            &mut s,
            "server",
            "src/Data/Voucher.cs",
            Anchor::Line { side: Side::New, line: 9 },
            "A thread",
            Some("claude"),
            None,
        );
    }
    settle(&mut rt);
    let json = rain_comments::comments_json_string(&rt.state.mirror, None);
    let text = rain_comments::comments_output(&rt.state.mirror, None);
    three(&mut rt);
    assert_eq!(rt.state.mirror.notes.len(), 3);
    assert_eq!(rain_comments::comments_json_string(&rt.state.mirror, None), json);
    let out = rain_comments::comments_output(&rt.state.mirror, None);
    assert_eq!(out, text);
    assert!(!out.contains("cents") && !out.contains("voucher row"), "{out}");
}

#[test]
fn note_bodies_render_as_markdown() {
    let mut rt = runtime(app(story(), true));
    let ids = push(&mut rt, vec![note(NoteKind::File, VOUCHER, None, "Adds a **bold** claim.")]);
    goto(&mut rt, VOUCHER, None);
    let card = live(&rt, &format!("note-{}", ids[0])).unwrap();
    let texts: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.starts_with(&card.path))
        .filter_map(|e| e.text)
        .collect();
    assert!(texts.iter().any(|t| t == "Adds a bold claim."), "{texts:?}");
    assert!(!texts.iter().any(|t| t.contains("**")), "{texts:?}");
}
