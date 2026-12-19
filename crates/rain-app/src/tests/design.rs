use super::*;
use crate::design::{observe, reconcile};

fn presented(rt: &mut Runtime<App>) {
    settle(rt);
    for _ in 0..5 {
        if !observe(rt) {
            return;
        }
        rt.update_if(|s, _| reconcile(&mut s.design));
        settle(rt);
    }
    panic!("inspector continued to request frames");
}

fn inspect(rt: &mut Runtime<App>, x: f32, y: f32) {
    rt.update(|s, _| s.design.toggle());
    presented(rt);
    rt.pointer_move(x, y);
    presented(rt);
    assert_eq!(rt.state.design.point, Some([x, y]));
}

#[test]
fn shield_keeps_the_layout_and_pin_follows_a_resize() {
    let mut rt = runtime(app(story(), true));
    assert!(!observe(&rt));
    let before = rt.presented("body").unwrap();
    let (x, y) = rt.find("list-grip").unwrap();
    inspect(&mut rt, x, y);
    assert_eq!(rt.presented("body").unwrap(), before);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    presented(&mut rt);
    let has = |rt: &Runtime<App>, word: &str| rt.elements().iter().any(|n| n.text.as_deref() == Some(word));
    assert!(has(&rt, "Pinned"));
    press(&mut rt, Key::Command('c'), ctrl());
    let report = rt.copy_request.take().unwrap();
    assert!(report.content().text().contains("list-grip"));
    typed(&mut rt, "d");
    presented(&mut rt);
    assert!(has(&rt, "Padding LTRB"));
    press(&mut rt, Key::Command('c'), ctrl());
    let report = rt.copy_request.take().unwrap();
    assert!(report.content().text().contains("Margin LTRB"));
    rt.set_viewport((1100., 740.), 2.);
    presented(&mut rt);
    assert!(has(&rt, "Pinned"));
    assert_eq!(rt.presented("rain-design").unwrap().0, [0., 0., 1100., 740.]);
    press(&mut rt, Key::Escape, Mods::default());
    assert!(rt.state.design.enabled && !has(&rt, "Pinned"));
    press(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.design.enabled && rt.find("rain-design").is_none());
}

#[test]
#[ignore = "requires a GPU; writes PNGs to target/design"]
fn design_gallery() {
    use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer, write_png};
    let dir = workspace("target/design");
    std::fs::create_dir_all(&dir).unwrap();
    let gpu = Gpu::headless();
    let (fonts, families) = crate::fonts();
    for (name, x, y) in [
        ("reader", 125., 149.),
        ("split", 470., 213.),
        ("palette", 565., 255.),
        ("overview", 500., 180.),
        ("map", 530., 300.),
        ("tour-step", 896., 545.),
        ("conversation", 1080., 215.),
        ("shortcuts", 570., 244.),
        ("narrow", 95., 194.),
        ("compare", 125., 159.),
        ("finish", 600., 295.),
        ("menu", 1025., 185.),
        ("peek", 650., 345.),
    ] {
        let mut a = app(story(), true);
        let scene = match name {
            "menu" | "shortcuts" | "narrow" | "compare" => "reader",
            other => other,
        };
        shell_scene(scene)(&mut a);
        if name == "menu" {
            a.menus.more = true;
        }
        if name == "shortcuts" {
            a.open_shortcuts()
        }
        let dark = matches!(name, "reader" | "map" | "palette" | "conversation" | "compare" | "peek");
        let scale = if matches!(name, "split" | "narrow") { 2. } else { 1. };
        let size = if name == "split" {
            (2080., 900.)
        } else if name == "narrow" {
            (560., 640.)
        } else {
            (1200., 760.)
        };
        a.settings.theme = if dark { Theme::Dark } else { Theme::Light };
        let mut rt = Runtime::with_text(a, view, size, Env::new(dark, scale), rune::text::TextSystem::new(fonts, families));
        rt.on_key = Some(on_key);
        rt.poll = Some(|s, _, tx| s.poll(tx));
        rt.frame(0.);
        settle(&mut rt);
        if name == "split" {
            assert_eq!(rt.state.effective_mode(), rain_diffview::DiffMode::Split);
        }
        inspect(&mut rt, x, y);
        match name {
            "compare" => {
                rt.pointer_down(x, y);
                rt.pointer_up(x, y);
                rt.pointer_move(x, y + 26.);
                rt.update(|s, _| s.design.alt = true);
            }
            "reader" | "overview" => typed(&mut rt, "d"),
            "map" => typed(&mut rt, "bbc"),
            _ => {}
        }
        presented(&mut rt);
        let (w, h) = ((size.0 * scale) as u32, (size.1 * scale) as u32);
        let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        let target = Offscreen::new(&gpu.device, w, h);
        renderer.upload_images(&gpu.device, &gpu.queue, &mut rt.images);
        renderer.prepare(&gpu.device, &gpu.queue, &mut rt.text.atlas, &rt.instances, (w, h));
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        renderer.draw(&mut encoder, &target.view, rt.clear_color());
        target.copy(&mut encoder);
        renderer.submit(&gpu.queue, encoder);
        write_png(&dir.join(format!("{name}.png")), w, h, &target.read(&gpu.device)).unwrap();
    }
}

#[test]
fn inspecting_allows_scroll_and_releases_an_unmounted_virtual_row() {
    scroll_past_pin(false);
}

#[test]
fn pause_scroll_resume_drops_an_unmounted_virtual_row() {
    scroll_past_pin(true);
}

fn scroll_past_pin(pause: bool) {
    let mut rt = runtime(app(workspace("fixtures/m.patch"), false));
    let (x, y) = rt.find("diff-col").unwrap();
    inspect(&mut rt, x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    presented(&mut rt);
    let pinned = |rt: &Runtime<App>| rt.elements().iter().any(|n| n.text.as_deref() == Some("Pinned"));
    assert!(pinned(&rt));
    if pause {
        typed(&mut rt, " ");
    }
    rt.wheel(x, y, -4500.);
    presented(&mut rt);
    assert!(rt.state.ruler.live.get()[0] > 1000.);
    if pause {
        typed(&mut rt, " ");
        presented(&mut rt);
    }
    assert!(rt.state.design.enabled && !rt.state.design.paused);
    assert!(!pinned(&rt));
    assert!(rt.find("rain-design").is_some());
}

#[test]
fn keyboard_navigation_exposes_button_help_without_activating_it() {
    let mut rt = runtime(app(story(), true));
    let (x, y) = rt.find("finish-review").unwrap();
    inspect(&mut rt, x, y);
    typed(&mut rt, "d");
    presented(&mut rt);
    let tooltip = |rt: &Runtime<App>| {
        rt.elements()
            .iter()
            .any(|n| n.text.as_deref().is_some_and(|t| t.contains("Verdict and summary for this round")))
    };
    for _ in 0..4 {
        if tooltip(&rt) {
            break;
        }
        press(&mut rt, Key::Up, Mods::default());
        presented(&mut rt);
    }
    assert!(tooltip(&rt));
    assert!(!rt.state.layout.is_open(crate::app::Overlay::Finish));
}

#[test]
fn small_inspector_offers_full_copy_when_style_rows_are_clipped() {
    let mut rt = runtime(app(story(), true));
    rt.set_viewport((900., 220.), 1.);
    settle(&mut rt);
    let (x, y) = rt.find("list-grip").unwrap();
    inspect(&mut rt, x, y);
    typed(&mut rt, "d");
    presented(&mut rt);
    assert!(rt.elements().iter().any(|n| n.text.as_deref() == Some("More fields")));
    press(&mut rt, Key::Command('c'), ctrl());
    let report = rt.copy_request.take().unwrap();
    let text = report.content().text();
    assert!(text.contains("list-grip") && text.contains("Padding LTRB") && text.contains("Margin LTRB"));
}

#[test]
fn inspecting_a_scroll_does_not_copy_the_scene() {
    let mut rt = runtime(app(workspace("fixtures/m.patch"), false));
    let (x, y) = rt.find("diff-col").unwrap();
    inspect(&mut rt, x, y);
    let count = rt.elements().len();
    assert!(count > 1000);
    let mut calls = 0;
    for _ in 0..12 {
        rt.wheel(x, y, -60.);
        rt.frame(1. / 60.);
        let before = allocations();
        let changed = observe(&rt);
        calls += allocations() - before;
        if changed {
            rt.update_if(|s, _| reconcile(&mut s.design));
        }
    }
    assert!(rt.state.ruler.live.get()[0] > 0.);
    assert!(
        calls < count as u64,
        "{calls} observer allocations in 12 wheel frames, {count} elements"
    );
}

#[test]
fn disabled_observer_stays_idle_across_hover_scroll_and_toggle() {
    let mut rt = runtime(app(workspace("fixtures/m.patch"), false));
    let (x, y) = rt.find("diff-col").unwrap();
    for round in 0..2 {
        if round == 1 {
            inspect(&mut rt, x, y);
            rt.update(|s, _| s.design.toggle());
            settle(&mut rt);
        }
        for i in 0..12 {
            rt.pointer_move(x, y + i as f32 * 20.);
            rt.wheel(x, y, -60.);
            rt.frame(1. / 60.);
            let before = allocations();
            assert!(!observe(&rt));
            assert_eq!(allocations(), before);
        }
    }
}

fn has_label(rt: &Runtime<App>, text: &str) -> bool {
    rt.elements().iter().any(|n| n.text.as_deref() == Some(text))
}

fn draw_mark(rt: &mut Runtime<App>, [x, y]: [f32; 2], [end_x, end_y]: [f32; 2]) {
    rt.pointer_down(x, y);
    rt.frame(0.);
    rt.pointer_move(end_x, end_y);
    rt.frame(0.);
    rt.pointer_up(end_x, end_y);
    presented(rt);
}

#[test]
fn manual_guides_preview_place_and_scroll_in_window_points() {
    let mut rt = runtime(app(workspace("fixtures/m.patch"), false));
    let (x, y) = rt.find("diff-col").unwrap();
    inspect(&mut rt, x, y);
    typed(&mut rt, "h");
    rt.pointer_move(220., 130.);
    presented(&mut rt);
    assert!(has_label(&rt, "Y 130 pt"));
    draw_mark(&mut rt, [220., 130.], [220., 130.]);
    draw_mark(&mut rt, [220., 181.], [220., 181.]);
    typed(&mut rt, "v");
    draw_mark(&mut rt, [280., 130.], [280., 130.]);
    assert!(has_label(&rt, "Y 130 pt") && has_label(&rt, "Y 181 pt") && has_label(&rt, "51"));
    assert!(has_label(&rt, "X 280 pt"));
    press(&mut rt, Key::Right, Mods::default());
    assert!(has_label(&rt, "X 281 pt"));
    press(
        &mut rt,
        Key::Left,
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    assert!(has_label(&rt, "X 271 pt"));
    rt.wheel(x, y, -4500.);
    presented(&mut rt);
    assert!(rt.state.ruler.live.get()[0] > 1000.);
    assert!(has_label(&rt, "X 271 pt") && has_label(&rt, "Y 130 pt"));
    rt.set_viewport((900., 740.), 2.);
    presented(&mut rt);
    assert!(has_label(&rt, "X 271 pt") && has_label(&rt, "Y 130 pt"));
    press(&mut rt, Key::Delete, Mods::default());
    rt.pointer_leave();
    presented(&mut rt);
    assert!(!has_label(&rt, "X 271 pt") && has_label(&rt, "Y 130 pt"));
    press(
        &mut rt,
        Key::Delete,
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    assert!(!has_label(&rt, "Y 130 pt") && !has_label(&rt, "Y 181 pt"));
}

#[test]
fn manual_rectangles_show_live_size_and_support_edit_cancel_and_reset() {
    let mut rt = runtime(app(story(), true));
    inspect(&mut rt, 300., 220.);
    typed(&mut rt, "rsb");
    rt.pointer_down(211., 163.);
    rt.frame(0.);
    rt.pointer_move(101., 109.);
    presented(&mut rt);
    assert!(has_label(&rt, "(100, 108) · 112 × 56 pt"));
    rt.pointer_up(101., 109.);
    presented(&mut rt);
    draw_mark(&mut rt, [150., 130.], [170., 150.]);
    let moved = "(120, 128) · 112 × 56 pt";
    assert!(has_label(&rt, moved));

    rt.pointer_down(232., 184.);
    rt.frame(0.);
    rt.pointer_move(257., 208.);
    presented(&mut rt);
    assert!(has_label(&rt, "(120, 128) · 136 × 80 pt"));
    press(&mut rt, Key::Escape, Mods::default());
    rt.pointer_up(257., 208.);
    presented(&mut rt);
    assert!(has_label(&rt, moved) && has_label(&rt, "Measure"));
    draw_mark(&mut rt, [232., 184.], [257., 208.]);
    assert!(has_label(&rt, "(120, 128) · 136 × 80 pt"));
    draw_mark(&mut rt, [370., 306.], [440., 393.]);
    assert!(has_label(&rt, "(372, 308) · 68 × 84 pt"));
    typed(&mut rt, "h");
    draw_mark(&mut rt, [400., 350.], [400., 350.]);
    assert!(has_label(&rt, "Y 352 pt") && has_label(&rt, "(372, 308) · 68 × 84 pt"));
    press(&mut rt, Key::Escape, Mods::default());
    assert!(has_label(&rt, "Design") && has_label(&rt, "(372, 308) · 68 × 84 pt"));
    press(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.design.enabled);

    inspect(&mut rt, 300., 220.);
    typed(&mut rt, "r");
    assert!(!has_label(&rt, "(372, 308) · 68 × 84 pt"));
}
