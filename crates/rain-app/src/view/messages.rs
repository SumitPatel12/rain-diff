//! Reader banners and single-action snackbars.

use rune::{Cursor, El, Tx, el, row, text};
use rune_kit::Kit;

use super::icons;
use super::ui::{Activate, outline, sr};
use crate::app::App;
use crate::theme::{TYPE, radius};

pub(super) enum Banner {
    Warning,
    InsetWarning,
    Success,
}

pub(super) type Action = (&'static str, fn(&mut App, &mut Tx));

/// A quiet action: muted text, the hover overlay.
fn quiet_button(key: String, label: &'static str, k: &Kit) -> El {
    k.interactive(
        row()
            .key(key)
            .role("button")
            .label(label)
            .h(24.0)
            .px(8.0)
            .items_center()
            .radius(radius::SMALL)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .child(text(label).font(TYPE.small).color(k.c.text_muted).a11y_hidden()),
    )
}

/// Reader strips truncate at one line. Inset warnings wrap inside the reader.
pub(super) fn banner(key: &str, msg: String, style: Banner, actions: &[Action], k: &Kit) -> El {
    let (tone, icon) = match style {
        Banner::Warning | Banner::InsetWarning => (&k.c.warning, &icons::WARN),
        Banner::Success => (&k.c.success, &icons::RELOAD),
    };
    let mut r = row()
        .key(key.to_owned())
        .role("status")
        .label(msg.clone())
        .w_full()
        .min_h(34.0)
        .gap(10.0)
        .items_center()
        .fill(tone.bg)
        .child(icons::draw(icon, 16.0, tone.fg));
    let label = text(msg).font(TYPE.small).color(k.c.text_base).grow(1.0).shrink().a11y_hidden();
    let inset = matches!(style, Banner::InsetWarning);
    r = if inset {
        r.px(12.0)
            .py(6.0)
            .radius(radius::BUTTON)
            .border(1.0, tone.border)
            .child(label.wrap())
    } else {
        r.pl(12.0).pr(10.0).py(4.0).child(label.truncate())
    };
    for (i, &(label, f)) in actions.iter().enumerate() {
        let b = if i == 0 {
            outline(format!("{key}-action"), label, None, 24.0, k)
        } else {
            quiet_button(format!("{key}-action-{i}"), label, k)
        };
        r = r.child(b.on_activate_tx(f));
    }
    if inset {
        row().w_full().px(10.0).pt(8.0).child(r)
    } else {
        r.child(
            el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(1.0)
                .fill(sr(k).0.hairline)
                .a11y_hidden(),
        )
    }
}

/// A one-line note that the next one replaces: inverted (text on the ground's colour), with
/// one bold action.
/// `help` is the action's tooltip; empty for none.
pub(crate) fn snackbar(key: &str, msg: String, action: Option<Action>, help: String, k: &Kit) -> El {
    let (surf, r) = sr(k);
    let mut b = row()
        .key(key.to_owned())
        .role("status")
        .label(msg.clone())
        .h(38.0)
        .pl(14.0)
        .pr(8.0)
        .gap(14.0)
        .items_center()
        .radius(radius::CARD)
        .fill(k.c.text_base)
        .shadow(12.0, 30.0, r.shadow)
        .child(text(msg).font(TYPE.ui).color(surf.bar).truncate().shrink().a11y_hidden());
    if let Some((label, f)) = action {
        let mut act = row();
        if !help.is_empty() {
            act = act.help(help);
        }
        b = b.child(
            act.key(format!("{key}-action"))
                .role("button")
                .label(label)
                .h(28.0)
                .px(8.0)
                .items_center()
                .radius(radius::SMALL)
                .cursor(Cursor::Pointer)
                .hover(surf.bar.alpha(0.08))
                .child(text(label).font(TYPE.strong).color(r.on_accent).a11y_hidden())
                .on_press(f),
        );
    }
    b
}
