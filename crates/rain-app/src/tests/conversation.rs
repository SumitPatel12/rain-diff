//! The Conversation sidebar's thread cards.

use rain_comments::ops;
use rain_core::{Anchor, Side};
use rune::{Key, Mods, Runtime};

use super::*;
use crate::app::Overlay;

const LONG: &str = "The voucher total is summed before the vouchers exist, so the account's balance is off by every voucher added in this request. Move RefreshTotal inside the same unit of work.\n\nSee `AccountService.Save`.";

/// The story with a long comment and a short one, the Conversation open.
pub(super) fn two_comments() -> (Runtime<App>, String, String) {
    let mut a = app(story(), true);
    let g = (0..a.keys.len()).find(|&g| a.diff.files()[g].additions > 3).unwrap();
    let f = a.diff.files()[g].clone();
    let line = f.lines.iter().find(|l| l.new != 0).unwrap().new;
    let (repo, path) = (a.repo_tag(g).to_owned(), f.path.clone());
    let at = Anchor::Line { side: Side::New, line };
    let (long, short) = a.mutate(|s| {
        (
            ops::add_thread(s, &repo, &path, at, LONG, None, None),
            ops::add_thread(s, &repo, &path, at, "Nice.", None, None),
        )
    });
    a.open_overlay(Overlay::Conversation);
    (runtime(a), long, short)
}

fn info(rt: &Runtime<App>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

#[test]
fn a_clipped_comment_shows_more_and_folds_back_while_a_short_one_has_no_control() {
    let (mut rt, long, short) = two_comments();
    assert!(rt.find(&format!("conv-more-{short}")).is_none(), "nothing hidden, no control");
    let more = format!("conv-more-{long}");
    let card = format!("conv-{long}");
    let b = info(&rt, &more);
    assert!(b.focusable && b.role == "button");
    assert_eq!(b.label.as_deref(), Some("Show the whole comment"));
    assert_eq!(b.expanded, Some(false));
    assert!(rt.find(&format!("conv-full-{long}")).is_none());
    let folded = info(&rt, &card).rect[3];

    tap(&mut rt, &more);
    assert!(rt.state.conversation.expanded.contains(&long));
    assert!(rt.state.layout.is_open(Overlay::Conversation), "the card's own press doesn't fire");
    assert!(rt.find(&format!("conv-full-{long}")).is_some());
    let texts: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(
        texts.iter().any(|t| t.contains("Move RefreshTotal inside")),
        "the second sentence shows"
    );
    let b = info(&rt, &more);
    assert_eq!(b.label.as_deref(), Some("Show less of this comment"));
    assert_eq!(b.expanded, Some(true));
    assert!(info(&rt, &card).rect[3] > folded + 20.0, "the card grows to the whole text");
    assert!(rt.find(&format!("conv-full-{short}")).is_none(), "per thread");

    tap(&mut rt, &more);
    assert!(rt.state.conversation.expanded.is_empty());
    assert!(rt.find(&format!("conv-full-{long}")).is_none());
    assert!((info(&rt, &card).rect[3] - folded).abs() < 0.5, "back to one line");
}

#[test]
fn show_more_is_reached_with_tab_and_pressed_with_space() {
    let (mut rt, long, _) = two_comments();
    let more = format!("conv-more-{long}");
    assert!(tab_to(&mut rt, &more), "Tab reaches Show more");
    press(&mut rt, Key::Text(" ".into()), Mods::default());
    assert!(rt.state.conversation.expanded.contains(&long), "Space presses it");
}

#[test]
fn a_one_sentence_comment_too_wide_for_the_card_is_clipped() {
    let mut a = app(story(), true);
    let g = (0..a.keys.len()).find(|&g| a.diff.files()[g].additions > 3).unwrap();
    let f = a.diff.files()[g].clone();
    let line = f.lines.iter().find(|l| l.new != 0).unwrap().new;
    let (repo, path) = (a.repo_tag(g).to_owned(), f.path.clone());
    let at = Anchor::Line { side: Side::New, line };
    let id = a.mutate(|s| {
        ops::add_thread(
            s,
            &repo,
            &path,
            at,
            "Validate the amount before the voucher is saved to the account",
            None,
            None,
        )
    });
    a.open_overlay(Overlay::Conversation);
    let rt = runtime(a);
    assert!(rt.find(&format!("conv-more-{id}")).is_some());
}

#[test]
fn the_state_filter_is_a_menu_that_picks_one_state() {
    let (mut rt, _, _) = two_comments();
    tap(&mut rt, "conv-filter-state");
    assert!(rt.state.menus.conv_state, "the press opens the menu");
    assert_eq!(rt.state.conversation.filter.state, None, "and picks nothing yet");
    let item = |rt: &Runtime<App>, label: &str| {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.role.starts_with("menuitem") && e.label.as_deref() == Some(label))
            .and_then(|e| e.key)
            .unwrap_or_else(|| panic!("no menu item {label}"))
    };
    let k = item(&rt, "Resolved");
    tap(&mut rt, &k);
    assert_eq!(rt.state.conversation.filter.state, Some(rain_core::ThreadState::Resolved));
    assert!(!rt.state.menus.conv_state, "picking closes it");
    tap(&mut rt, "conv-filter-state");
    let k = item(&rt, "Any state");
    tap(&mut rt, &k);
    assert_eq!(rt.state.conversation.filter.state, None);
}

#[test]
fn all_resets_both_the_chips_and_the_thread_state() {
    let (mut rt, _, short) = two_comments();
    let all = "conv-filter-all";
    assert_eq!(info(&rt, all).label.as_deref(), Some("All"));
    tap(&mut rt, "conv-filter-agent");
    tap(&mut rt, "conv-filter-waiting");
    rt.update(|s, _| s.conversation.filter.state = Some(rain_core::ThreadState::Resolved));
    settle(&mut rt);
    let card = format!("conv-{short}");
    assert!(rt.find(&card).is_none());
    tap(&mut rt, all);
    assert!(rt.state.conversation.filter.is_empty());
    assert!(rt.find(&card).is_some());
    tap(&mut rt, all);
    assert!(rt.state.conversation.filter.is_empty());
}

#[test]
fn a_reply_chain_shows_whole_under_each_author_and_the_card_lines_up() {
    let (mut rt, _, short) = two_comments();
    let id = short.clone();
    rt.update(move |s, _| {
        s.mutate(|ss| ops::reply(ss, &id, "Fixed in the next commit.", Some("claude")));
    });
    settle(&mut rt);
    let more = format!("conv-more-{short}");
    assert!(rt.find(&more).is_some(), "a reply puts the control on a one-line comment");
    tap(&mut rt, &more);
    let texts: Vec<String> = rt.elements().into_iter().filter(|e| !e.exiting).filter_map(|e| e.text).collect();
    for want in ["You", "Claude", "Nice.", "Fixed in the next commit."] {
        assert!(texts.iter().any(|t| t == want), "{want} shows: {texts:?}");
    }
    let card = format!("conv-{short}");
    let left = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.path.contains(&card) && e.text.as_deref() == Some("Show less"))
        .unwrap()
        .rect[0];
    let body = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.path.contains(&card) && e.text.as_deref() == Some("Nice."))
        .unwrap()
        .rect[0];
    assert_eq!(left, body, "Show less starts where the text does");
}

#[test]
fn folding_rounds_keeps_the_header_and_reopens_newest_first() {
    let (mut rt, _, _) = two_comments();
    rt.update(|s, _| {
        s.mutate(|session| {
            session
                .rounds
                .extend([1, 2].map(|n| rain_core::ReviewRound { n, ..Default::default() }));
            session.bump_comments();
        });
    });
    settle(&mut rt);
    let header = "conv-section-rounds";
    tap(&mut rt, header);
    assert_eq!(info(&rt, header).label.as_deref(), Some("Show rounds"));
    assert!(rt.find("conv-round-2").is_none());
    tap(&mut rt, header);
    assert!(rt.find("conv-round-2").unwrap().1 < rt.find("conv-round-1").unwrap().1);
}

#[test]
fn every_section_header_folds_its_threads() {
    let (mut rt, long, _) = two_comments();
    let section = rt.state.conversation_section(crate::app::conversation::Section::Yours);
    assert!(section.iter().any(|t| t.id == long), "the comment is the user's");
    let header = "conv-section-yours";
    assert_eq!(info(&rt, header).role, "button");
    assert_eq!(info(&rt, header).label.as_deref(), Some("Fold Yours"));
    assert!(rt.find(&format!("conv-{long}")).is_some());
    tap(&mut rt, header);
    assert!(rt.find(&format!("conv-{long}")).is_none(), "{header} folds");
    assert_eq!(info(&rt, header).label.as_deref(), Some("Show Yours"));
    tap(&mut rt, header);
    assert!(rt.find(&format!("conv-{long}")).is_some(), "and opens again");
}
