from build import *
here=Path(__file__).parent
def edit(path, before, after):
    data=path.read_text()
    if after in data: return
    assert data.count(before)==1, (path,before)
    path.write_text(data.replace(before,after))

def app():
    a=src/'crates/rain-app/src'
    shutil.copy(here/'driver.rs',a/'lab.rs')
    edit(a/'lib.rs','mod app;', 'pub mod lab;\nmod app;')
    edit(a/'lib.rs','    let w = waker.clone();','    lab::mark("setup"); let _ = lab::WAKE.set(waker.clone());\n    let w = waker.clone();')
    edit(a/'lib.rs','    s.poll(tx)\n}', '    s.poll(tx) | lab::poll(s,tx)\n}')
    edit(a/'lib.rs','    icon::dock();\n    let on_focus', '    lab::mark("run");\n    icon::dock();\n    let on_focus')
    edit(a/'app/mod.rs','    pub fn install(&mut self, d: Data) {','    pub fn install(&mut self, d: Data) { crate::lab::mark("install");')
    edit(a/'app/mod.rs','                            self.install(d);','                            self.install(d); crate::lab::mark("installed");')
    edit(a/'load.rs','    let t0 = Instant::now();\n    let (overview,','    crate::lab::mark("load"); let t0 = Instant::now();\n    let (overview,')
    edit(a/'load.rs','    let diff_ms = ms(t1);','    let diff_ms = ms(t1); crate::lab::mark("diff");')
    edit(a/'load.rs','        let warm = needs_warm(&data);','        crate::lab::mark("loaded"); let warm = needs_warm(&data);')
    edit(a/'load.rs','s.spawn(|| rain_git::changed_under_w(dir, &resolved))','s.spawn(|| {let v=rain_git::changed_under_w(dir, &resolved); crate::lab::mark("numstat"); v})')
    edit(a/'load.rs','        (patch, numstat.and_then','        crate::lab::mark("patch"); (patch, numstat.and_then')
    edit(a/'view/mod.rs','    let scheme = scheme_of(s, cx);\n    s.seen_scheme','    if s.phase==Phase::Ready { crate::lab::mark("view"); if crate::lab::rain_lab_tag()==0 {crate::lab::rain_lab_draw(0);} }\n    let scheme = scheme_of(s, cx);\n    s.seen_scheme')
    edit(src/'crates/rain-cli/src/lib.rs','pub fn main() {','pub fn main() { rain_app::lab::mark("main");')

def runtime():
    edit(rune/'crates/rune-runtime/src/runtime/frame/hidden.rs','        if !self.rests_but_motion() { return None; }',"""        #[allow(unsafe_code)]
        if unsafe { unsafe extern "C" { fn rain_lab_pending() -> bool; } rain_lab_pending() } { return Some(true); }
        if !self.rests_but_motion() { return None; }""")
    edit(rune/'crates/rune-gpu/src/metal/queue.rs','let submitted = lab_time();',"""let tag = unsafe { unsafe extern "C" { fn rain_lab_tag() -> usize; } rain_lab_tag() };
            eprintln!("LAB tag {id} {tag}");
            let submitted = lab_time();""")
    f=rune/'crates/rune-runtime/src/runtime/frame/step.rs'
    edit(f,'        // Each queued action runs', '''        #[allow(unsafe_code)]
        let lab_input = unsafe {
            unsafe extern "C" { fn rain_lab_input() -> usize; }
            rain_lab_input()
        };
        let lab_begin = std::time::Instant::now();
        if lab_input != 0 {
            let (x,y) = self.find("diff-col").unwrap();
            self.wheel(x,y,-60.);
        }
        // Each queued action runs''')
    edit(f,'        let mut animating = self.step_motion(app, dt, instant_scroll, commits0 == 0 || instant_scroll);','''        let before_motion = lab_begin.elapsed();
        let mut animating = self.step_motion(app, dt, instant_scroll, commits0 == 0 || instant_scroll);
        if lab_input != 0 {
            #[allow(unsafe_code)]
            let at=unsafe { unsafe extern "C" { fn CACurrentMediaTime() -> f64; fn rain_lab_draw(i:usize); } rain_lab_draw(lab_input); CACurrentMediaTime() };
            eprintln!("LAB motion {} {} {} {} {}", lab_input, at, before_motion.as_secs_f64(), lab_begin.elapsed().as_secs_f64(), self.commit.commits-commits0);
        }''')
if __name__=='__main__':
    runtime()
    app()
