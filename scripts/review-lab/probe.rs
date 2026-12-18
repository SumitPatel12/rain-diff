use super::*;
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use serde_json::json;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.
}
fn digest(v: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}
fn rss() -> usize {
    let out = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().parse::<usize>().unwrap() * 1024
}

#[test]
fn measured_review() {
    let dir = PathBuf::from(std::env::var_os("RAIN_LAB_DIR").unwrap());
    let launch = Launch {
        session: "trial".into(),
        clean: true,
        repos: vec![RepoLaunch {
            dir: dir.join("repo"),
            base: "HEAD^".into(),
            target: "HEAD".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let start = Instant::now();
    let mut app = App::new(launch.clone(), Arc::new(Shared::default()), None, None);
    app.settings.layout = ViewLayout::Split;
    let data = load::load(&launch, &app.shared, &|_| {}).unwrap();
    let git_ms = data.timings.diff_ms;
    let loaded = ms(start);
    app.install(data);
    let installed = ms(start);
    let mut rt = Runtime::new(app, view, (1600., 1000.), Env::new(true, 1.));
    rt.on_key = Some(on_key);
    rt.poll = Some(|s: &mut App, _, tx| s.poll(tx));
    rt.set_font_smoothing(rune::FontSmoothing::Off);
    rt.frame(0.);
    let first_cpu = ms(start);
    let gpu = Gpu::headless();
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let target = Offscreen::new(&gpu.device, 1600, 1000);
    let mut draw = |rt: &mut Runtime<App>, read: bool| {
        renderer.upload_images(&gpu.device, &gpu.queue, &mut rt.images);
        renderer.prepare(&gpu.device, &gpu.queue, &mut rt.text.atlas, &rt.instances, (1600, 1000));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        renderer.draw(&mut enc, &target.view, rt.clear_color());
        if read {
            target.copy(&mut enc);
        }
        renderer.submit(&gpu.queue, enc);
        if read { target.read(&gpu.device) } else { vec![] }
    };
    let pixels = draw(&mut rt, true);
    let first = ms(start);
    let image = digest(&pixels);
    assert_eq!(pixels.len(), 1600 * 1000 * 4);
    drop(pixels);
    let first_rss = rss();
    let index = rt.state.diff.heap_bytes();
    let files = rt.state.keys.len();
    let lines: usize = rt.state.diff.files().iter().map(|f| f.lines.len()).sum();
    assert!(files >= 300 && lines > 50000);
    let content = digest((&rt.state.keys, &rt.state.hashes));
    settle(&mut rt);
    let biggest = rt
        .state
        .diff
        .files()
        .iter()
        .enumerate()
        .max_by_key(|(_, f)| f.lines.len())
        .unwrap()
        .0;
    let t = Instant::now();
    rt.update(|a, tx| {
        a.diff.set_collapsed(biggest, false);
        a.goto_file(biggest, tx);
    });
    rt.frame(1. / 60.);
    draw(&mut rt, false);
    let jump = ms(t);
    settle(&mut rt);
    let rows = rt.state.active().row_count();
    let expanded = rt.state.diff.heap_bytes();
    let (x, y) = rt.find("diff-col").unwrap();
    rt.pointer_move(x, y);
    settle(&mut rt);
    let mut cpu = Vec::with_capacity(100);
    let mut submit = Vec::with_capacity(100);
    let mut from = 0.;
    let mut alloc = 0;
    let mut built = 0;
    for i in 0..110 {
        if i == 10 {
            from = rt.state.active().scroll_offset();
            alloc = allocations();
            built = rain_diffview::line_builds();
        }
        let t = Instant::now();
        rt.wheel(x, y, -60.);
        rt.frame(1. / 60.);
        let frame = ms(t);
        draw(&mut rt, false);
        if i >= 10 {
            submit.push(ms(t));
            cpu.push(frame);
        }
    }
    let allocations = allocations() - alloc;
    let builds = rain_diffview::line_builds() - built;
    let delta = rt.state.active().scroll_offset() - from;
    assert!((delta - 6000.).abs() < 2., "delta {delta}, rows {rows}");
    let scrolled = digest(draw(&mut rt, true));
    let scroll_rss = rss();
    let mut scans = vec![];
    rt.update(|a, _| {
        a.open_find();
        a.settings.find_fuzzy = false;
    });
    for _ in 0..5 {
        for query in ["e", "account0", "RainMissingQ87", "service"] {
            rt.state.find.edit.text = query.to_owned();
            let t = Instant::now();
            rt.update(|a, _| a.run_find());
            let scan = ms(t);
            rt.frame(1. / 60.);
            draw(&mut rt, false);
            let total = ms(t);
            let hits = &rt.state.find.hits;
            scans.push((query, scan, total, hits.len(), digest(hits)));
        }
    }
    let t = Instant::now();
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    rt.frame(1. / 60.);
    draw(&mut rt, false);
    let enter = ms(t);
    let end_rss = rss();
    let result = json!({"files":files,"lines":lines,"git":git_ms,"loaded":loaded,"installed":installed,
      "cpu_first":first_cpu,"first":first,"image":image,"content":content,"rss":first_rss,"index":index,
      "rows":rows,"jump":jump,"expanded":expanded,"scrolled":scrolled,"scroll_rss":scroll_rss,
      "cpu":cpu,"submit":submit,"alloc":allocations,"builds":builds,"delta":delta,"scans":scans,"enter":enter,"end_rss":end_rss});
    println!("LAB {result}");
}
