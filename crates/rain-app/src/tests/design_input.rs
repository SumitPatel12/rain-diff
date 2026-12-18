use super::*;
use crate::app::Overlay;
use rune::Modifier;

fn toggle(rt: &mut Runtime<App>) {
    press(rt, Key::Command('i'), Mods { alt: true, ..ctrl() });
}

#[test]
fn shield_stops_finish_and_pausing_restores_pointer_access() {
    let mut rt = runtime(app(story(), true));
    press(&mut rt, Key::Command('i'), ctrl());
    assert!(!rt.state.design.enabled, "plain Ctrl+I stays available");
    let (x, y) = rt.find("finish-review").unwrap();
    assert!(rt.find("rain-design").is_none());
    toggle(&mut rt);
    assert!(rt.find("rain-design").is_some());
    assert_eq!(rt.find("finish-review"), Some((x, y)));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.secondary_down(x, y);
    rt.secondary_up(x, y);
    settle(&mut rt);
    press(&mut rt, Key::Enter, Mods::default());
    assert!(!rt.state.layout.is_open(Overlay::Finish));

    typed(&mut rt, " ");
    assert!(rt.find("rain-design").is_none());
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert!(rt.state.layout.is_open(Overlay::Finish));
    toggle(&mut rt);
    assert!(!rt.state.design.enabled);
}

#[test]
fn inspector_takes_keys_over_focused_palette_then_restores_it() {
    let mut rt = runtime(app(story(), true));
    press(&mut rt, Key::Command('k'), ctrl());
    typed(&mut rt, "spl");
    press(
        &mut rt,
        Key::Command('i'),
        Mods {
            cmd: true,
            logo: true,
            alt: true,
            ..Mods::default()
        },
    );
    typed(&mut rt, "b");
    press(&mut rt, Key::Enter, Mods::default());
    assert!(rt.state.palette.open);
    assert_eq!(rt.state.palette.edit.text, "spl");
    assert_eq!(rt.state.design.grid, 4);
    press(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.design.enabled);
    typed(&mut rt, "it");
    assert_eq!(rt.state.palette.edit.text, "split");
}

#[test]
fn palette_action_modes_and_modifier_release() {
    let mut rt = runtime(app(story(), true));
    rt.set_modifier_keys(true);
    press(&mut rt, Key::Command('k'), ctrl());
    typed(&mut rt, "toggle design mode");
    press(&mut rt, Key::Enter, Mods::default());
    assert!(!rt.state.palette.open);
    assert!(rt.state.design.enabled);
    for pressed in [true, false] {
        press(
            &mut rt,
            Key::Modifier {
                modifier: Modifier::AltLeft,
                pressed,
            },
            Mods {
                alt: pressed,
                ..Mods::default()
            },
        );
        assert_eq!(rt.state.design.alt, pressed);
    }
    for grid in [4, 8, 0] {
        typed(&mut rt, "b");
        assert_eq!(rt.state.design.grid, grid);
    }
    press(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.design.enabled);
}

#[test]
fn paused_escape_goes_to_the_app_first_and_idle_keys_do_not_commit() {
    let mut rt = runtime(app(story(), true));
    let (x, y) = rt.find("finish-review").unwrap();
    toggle(&mut rt);
    settle(&mut rt);
    rt.check_live_only(false);
    let commits = rune::commit_generation();
    for pressed in [true, false] {
        let key = Key::Modifier {
            modifier: Modifier::ShiftLeft,
            pressed,
        };
        press(
            &mut rt,
            key,
            Mods {
                shift: pressed,
                ..Mods::default()
            },
        );
    }
    typed(&mut rt, "xq");
    press(&mut rt, Key::Command('j'), ctrl());
    assert_eq!(
        rune::commit_generation(),
        commits,
        "a key that changes nothing leaves the view alone"
    );
    typed(&mut rt, " ");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert!(rt.state.layout.is_open(Overlay::Finish));
    press(&mut rt, Key::Escape, Mods::default());
    assert!(
        !rt.state.layout.is_open(Overlay::Finish),
        "Esc closes the overlay under a paused inspector"
    );
    assert!(rt.state.design.enabled && rt.state.design.paused);
}

#[test]
fn the_toggle_follows_the_key_when_ctrl_alt_types_a_character() {
    let mut rt = runtime(app(story(), true));
    press(&mut rt, Key::Command('k'), ctrl());
    let chord = KeyEvent {
        key: Key::Text("í".into()),
        mods: Mods { alt: true, ..ctrl() },
    };
    for on in [true, false] {
        rt.key_with(chord.clone(), rune::PhysicalKeyCode::KeyI, Some('i'));
        settle(&mut rt);
        assert_eq!(rt.state.design.enabled, on);
        assert_eq!(rt.state.palette.edit.text, "", "the chord's character is not typed");
    }
    rt.key_with(chord, rune::PhysicalKeyCode::KeyO, Some('o'));
    settle(&mut rt);
    assert!(!rt.state.design.enabled);
}
