//! The Tour overlay: a raised card at the reader's bottom-right, where code lines end, so the
//! spotlit lines' starts stay readable. No scrim: the reader's own dimming is the focus, and the
//! reader stays usable.

use rune::{Cursor, El, Tx, col, el, row, text};
use rune_kit::{Checkbox, Kit};

use super::icons;
use super::ui::{Activate, file_link_label, outline, sentence, sr};
use super::{STATUS_HEIGHT, TOOLBAR_HEIGHT, muted};
use crate::app::{App, FoundBy, PeekTarget, TourStage};
use crate::theme::{TYPE, radius};

const CARD_W: f32 = 440.0;
/// Room at the right for the diff's overview ruler.
const RULER_CLEAR: f32 = 30.0;

/// The card, with the reader's toasts stacked above it so neither covers the other.
pub(super) fn tour(s: &App, k: &Kit) -> Option<El> {
    let card = match s.tour.stage {
        TourStage::Start => Some(start(s, k)),
        TourStage::Step => step(s, k),
        TourStage::End => Some(end(s, k)),
    };
    let toasts = super::conversation::toasts(s, k);
    if card.is_none() && toasts.is_none() {
        return None;
    }
    let mut layer = col()
        .key("tour-layer")
        .w_full()
        .h_full()
        .gap(12.0)
        .pt(TOOLBAR_HEIGHT + 8.0)
        .pb(STATUS_HEIGHT + 12.0)
        .pr(RULER_CLEAR)
        .items_end()
        .justify_end();
    if let Some(t) = toasts {
        layer = layer.child(t);
    }
    if let Some(card) = card {
        let panel = col()
            .key("overlay-tour")
            .role("dialog")
            .label("Tour")
            .w(CARD_W)
            .max_h(560.0)
            .gap(8.0)
            .padding(16.0)
            .clip_rounded(radius::ISLAND)
            .on_press(|_: &mut App| {})
            .child(card);
        layer = layer.child(rune_kit::popover::raised(k, panel, radius::ISLAND));
    }
    Some(layer)
}

fn heading(t: impl rune::IntoTextStr, k: &Kit) -> El {
    text(t)
        .font(rune::tok::TextStyle::new(15.0, 600.0).lh(22.0))
        .color(k.c.text_base)
        .wrap()
}

fn primary(key: &'static str, label: impl Into<String>, k: &Kit) -> El {
    let label = label.into();
    let (_, r) = sr(k);
    k.interactive_with(
        row()
            .key(key)
            .role("button")
            .label(label.clone())
            .h(26.0)
            .px(10.0)
            .center()
            .radius(radius::BUTTON)
            .fill(r.accent)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .child(text(label).font(TYPE.small).color(r.on_accent).a11y_hidden()),
        k.c.contrast_hover,
        k.c.contrast_pressed,
    )
    .press_scale(0.97)
}

fn start(s: &App, k: &Kit) -> El {
    let n = s.tour_step_count();
    let title = s
        .brief_doc()
        .map(|d| d.title.as_str())
        .filter(|t| !t.is_empty())
        .unwrap_or("The brief");
    let resume = s.tour.step > 0 && s.tour.step < n && !s.tour.understood.is_empty();
    let go = if resume {
        format!("Resume at {}/{n}", s.tour.step + 1)
    } else {
        "Start".to_owned()
    };
    let actions = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(primary("tour-begin", go, k).on_activate_tx(App::begin_tour))
        .child(outline("tour-skip", "Skip to the reader", None, 26.0, k).on_activate(|s| {
            s.leave_tour();
        }));
    col()
        .key("tour-start")
        .w_full()
        .gap(8.0)
        .child(heading(format!("Tour · {title}"), k))
        .child(muted(format!("{n} steps · ~{} min", s.tour_minutes()), k).key("tour-length"))
        .child(
            text("Each step points at a range of the code; the rest of the diff dims while you read it.")
                .font(k.ty.ui)
                .color(k.c.text_base)
                .wrap(),
        )
        .child(
            Checkbox::new(s.tour.my_pass_first)
                .label("My pass first")
                .on_toggle(|s: &mut App| s.toggle_my_pass_first())
                .build(k)
                .key("tour-my-pass"),
        )
        .child(
            muted(
                "Findings on each step stay hidden until you have read it; the first Space on a step shows them.",
                k,
            )
            .wrap(),
        )
        .child(actions)
}

fn step(s: &App, k: &Kit) -> Option<El> {
    let v = s.tour_current()?;
    let i = s.tour.step;
    let place = if v.live {
        "Claude".to_owned()
    } else {
        format!("{}/{}", i + 1, s.tour_step_count())
    };
    let (_, r) = sr(k);
    let mut count = row()
        .gap(8.0)
        .items_center()
        .child(text(place).key("tour-count").font(TYPE.label).color(r.accent));
    if s.tour.understood.contains(&i) && !v.live {
        count = count.child(muted("understood", k));
    }
    let head = col()
        .w_full()
        .gap(2.0)
        .child(count)
        .child(heading(v.title.replace('`', ""), k).w_full());
    let mut c = col().key("tour-step").w_full().gap(8.0).child(head);
    if v.at.as_ref().is_some_and(|a| a.changed) {
        c = c.child(
            row()
                .key("tour-changed")
                .role("status")
                .px(6.0)
                .py(2.0)
                .radius(k.radius.sm)
                .fill(k.c.warning.bg)
                .child(
                    text("Diff changed · the code under this step moved or changed since the tour began")
                        .font(k.ty.small)
                        .color(k.c.warning.fg)
                        .wrap(),
                ),
        );
    }
    if !v.text.trim().is_empty() && v.text != v.title {
        c = c.child(
            col()
                .key("tour-text")
                .w_full()
                .child(super::overview::md_body(s, "tour", sentences(&v.text, 3), k)),
        );
    }
    let citation = match v.at {
        Some(a) => {
            let label = rain_overview::brief::cite_label(&a.key, Some(a.lines), &s.keys);
            let target = PeekTarget {
                key: a.key,
                lines: Some(a.lines),
                side: a.side,
                anchor: "tour-cite".into(),
                label,
            };
            super::overview::cite_link(target, k)
        }
        None => muted(format!("{} is not in this diff", v.cite.path), k)
            .wrap()
            .key("tour-cite-missing"),
    };
    c = c.child(row().w_full().gap(6.0).flex_wrap().child(citation));
    c = c.child(findings(s, i, k));
    let action = sentence(s.tour_space_does());
    let help = format!("{action}  Space");
    let nav = row()
        .w_full()
        .gap(6.0)
        .items_center()
        .child(nav_button(
            Nav::Back("Previous", "Previous step"),
            "tour-prev",
            rain_core::Command::PrevHunk,
            k,
            App::tour_prev,
        ))
        .child(el().grow(1.0))
        .child(primary("tour-space", action, k).on_activate_tx(App::tour_space).help(help))
        .child(nav_button(
            Nav::Forward("Next", "Next step, not marked understood"),
            "tour-next",
            rain_core::Command::NextHunk,
            k,
            App::tour_next,
        ));
    Some(c.child(nav))
}

/// A nav button's label, tooltip and which side its chevron sits on.
enum Nav {
    Back(&'static str, &'static str),
    Forward(&'static str, &'static str),
}

/// An outlined nav button with a chevron; its key lives in the tooltip only.
fn nav_button(nav: Nav, key: &'static str, cmd: rain_core::Command, k: &Kit, f: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    let (surf, _) = sr(k);
    let (label, help, back) = match nav {
        Nav::Back(l, h) => (l, h, true),
        Nav::Forward(l, h) => (l, h, false),
    };
    let chev = icons::draw(if back { &icons::CHEV_L } else { &icons::CHEV_R }, 14.0, k.c.text_muted);
    let word = text(label).font(TYPE.small).color(k.c.text_base).a11y_hidden();
    let b = row()
        .key(key)
        .role("button")
        .label(label)
        .help(crate::keys::tip(help, cmd))
        .h(26.0)
        .px(8.0)
        .gap(4.0)
        .center()
        .radius(radius::SMALL)
        .border(1.0, surf.card_border)
        .cursor(Cursor::Pointer)
        .focusable(true);
    let b = if back {
        b.child(chev).child(word)
    } else {
        b.child(word).child(chev)
    };
    k.interactive(b).press_scale(0.97).on_activate_tx(f)
}

/// "Findings at this step": a count while hidden, else who found what.
fn findings(s: &App, i: usize, k: &Kit) -> El {
    let f = s.tour_findings(i);
    let (surf, _) = sr(k);
    let mut c = col()
        .key("tour-findings")
        .w_full()
        .gap(6.0)
        .padding(10.0)
        .radius(radius::CARD)
        .fill(surf.well);
    if f.is_empty() {
        return c.child(muted("No findings on this range", k));
    }
    if s.tour_findings_hidden(i) && s.tour.live.is_none() {
        return c.child(
            muted(
                match f.len() {
                    1 => "1 finding here, hidden until you have read it · Space shows it".to_owned(),
                    n => format!("{n} findings here, hidden until you have read it · Space shows them"),
                },
                k,
            )
            .wrap()
            .key("tour-findings-hidden"),
        );
    }
    c = c.child(text("Findings at this step").font(k.ty.small_medium).color(k.c.text_muted));
    for x in f.iter().take(4) {
        let (fg, bg) = match x.who {
            FoundBy::Agent => (k.c.info.fg, k.c.info.bg),
            FoundBy::You => (k.c.success.fg, k.c.success.bg),
            FoundBy::Both => (k.c.warning.fg, k.c.warning.bg),
        };
        let id = x.id.clone();
        c = c.child(
            row()
                .key(format!("tour-finding-{}", x.id))
                .role("button")
                .w_full()
                .gap(6.0)
                .items_center()
                .on_press(move |s: &mut App, tx: &mut Tx| s.goto_thread(&id, tx))
                .child(
                    row()
                        .px(5.0)
                        .radius(k.radius.sm)
                        .fill(bg)
                        .child(text(x.who.label()).font(k.ty.small).color(fg)),
                )
                .child(text(x.body.clone()).font(k.ty.small).color(k.c.text_base).truncate().shrink()),
        );
    }
    if f.len() > 4 {
        c = c.child(muted(format!("+{} more", f.len() - 4), k));
    }
    c
}

fn end(s: &App, k: &Kit) -> El {
    let n = s.tour_step_count();
    let left = s.tour_uncovered();
    let mut c = col()
        .key("tour-end")
        .w_full()
        .gap(8.0)
        .child(heading("Tour done", k))
        .child(muted(format!("{}/{n} steps understood", s.tour.understood.len()), k))
        .child(
            text(format!("Not covered by the tour: {} file(s)", left.len()))
                .key("tour-uncovered-count")
                .font(k.ty.ui_medium)
                .color(k.c.text_base),
        );
    let mut list = col().key("tour-uncovered").w_full().gap(1.0);
    for &g in left.iter().take(10) {
        let key = s.keys[g].as_str();
        let (dir, name) = key.rsplit_once('/').unwrap_or(("", key));
        list = list.child(
            k.interactive(
                row()
                    .key(format!("tour-uncovered-{key}"))
                    .role("link")
                    .label(name)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .press_on_return()
                    .w_full()
                    .px(6.0)
                    .py(3.0)
                    .gap(8.0)
                    .items_center()
                    .radius(k.radius.sm),
            )
            .on_press(move |s: &mut App, tx: &mut Tx| s.tour_jump(g, tx))
            .child(file_link_label(name, k).font(k.ty.ui))
            .child(text(dir).font(k.ty.small).color(k.c.text_faint).truncate().shrink()),
        );
    }
    if left.len() > 10 {
        list = list.child(muted(format!("+{} more in the list", left.len() - 10), k));
    }
    c = c.child(list);
    c.child(
        row()
            .w_full()
            .gap(8.0)
            .child(nav_button(
                Nav::Back("Last step", "Back to the last step"),
                "tour-back",
                rain_core::Command::PrevHunk,
                k,
                App::tour_prev,
            ))
            .child(el().grow(1.0))
            .child(
                primary("tour-close", "Close", k)
                    .on_activate(|s| {
                        s.leave_tour();
                    })
                    .help(crate::keys::tip("Close the tour", rain_core::Command::NextHunk)),
            ),
    )
}

/// The first `n` sentences of `t`.
fn sentences(t: &str, n: usize) -> &str {
    let mut count = 0;
    for (i, c) in t.char_indices() {
        if matches!(c, '.' | '!' | '?') && t[i + 1..].starts_with(char::is_whitespace) {
            count += 1;
            if count == n {
                return &t[..=i];
            }
        }
    }
    t
}
