"""Add Metal timestamps to an isolated Rune source tree under Rain's target directory.

Run from the Rain root with a destination path. The caller can also supply an
existing isolated copy. No dependency checkout is modified.
"""
from pathlib import Path
import os
import shutil
import sys

dest = Path(sys.argv[1]).resolve()
if not dest.is_relative_to(Path("target").resolve()) or dest == Path("target").resolve():
    raise ValueError("expected temporary Rune copy under target/")
if not dest.exists():
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    source, = (cargo / "git/checkouts").glob("rune-*/6fa6274")
    shutil.copytree(source, dest, ignore=shutil.ignore_patterns(".git", "target"))

metal = dest / "crates/rune-gpu/src/metal"
surface = metal / "surface.rs"
queue = metal / "queue.rs"


def patch(file, changes):
    if not file.resolve().is_relative_to(dest) or file.stat().st_nlink != 1:
        raise ValueError("expected an independent source copy")
    text = file.read_text()
    for before, after in changes:
        if after in text:
            continue
        if text.count(before) != 1:
            raise ValueError(f"unexpected Rune source near {before}")
        text = text.replace(before, after)
    if text != file.read_text():
        file.write_text(text)


patch(surface, [
    ("pub(crate) struct MetalOutput {", """pub(crate) struct MetalOutput {
    pub(super) acquired: (f64, f64),"""),
    ("drawable: None,\n                    transaction:", """acquired: (0., 0.),
                    drawable: None,
                    transaction:"""),
    ("let Some((drawable, raw_texture)) = autoreleasepool", """let acquire_begin = super::queue::lab_time();
        let Some((drawable, raw_texture)) = autoreleasepool"""),
    ("let output = MetalOutput {", """let output = MetalOutput {
            acquired: (acquire_begin, super::queue::lab_time()),"""),
])

# Use Metal's own timestamps. Callbacks can arrive out of order and do not
# participate in frame pacing. Metal reports zero for skipped presentations.
clock = """
#[allow(unsafe_code)]
pub(super) fn lab_time() -> f64 {
    #[link(name = "QuartzCore", kind = "framework")]
    unsafe extern "C" { fn CACurrentMediaTime() -> f64; }
    // SAFETY: the host clock has no preconditions.
    unsafe { CACurrentMediaTime() }
}
"""
hooks = """
            use std::ptr::NonNull;
            use rune_objc::{msg_send, AnyObject, RcBlock, metal::MTLCommandBuffer};
            static LAB_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let id = LAB_ID.fetch_add(1, Ordering::Relaxed);
            let presented: RcBlock<dyn Fn(NonNull<MTLDrawable>)> =
                RcBlock::new(move |d: NonNull<MTLDrawable>| {
                    // SAFETY: Metal supplies the live drawable to its handler.
                    let at = unsafe { d.as_ref() }.presented_time();
                    eprintln!("LAB present {id} {at:.9}");
                });
            let completed: RcBlock<dyn Fn(NonNull<MTLCommandBuffer>)> =
                RcBlock::new(move |b: NonNull<MTLCommandBuffer>| {
                    let ptr = b.as_ptr().cast::<AnyObject>();
                    // SAFETY: these selectors return CFTimeInterval on the completed buffer.
                    let start: f64 = unsafe { msg_send![ptr, GPUStartTime] };
                    let end: f64 = unsafe { msg_send![ptr, GPUEndTime] };
                    eprintln!("LAB gpu {id} {start:.9} {end:.9}");
                });
            // SAFETY: Metal copies both blocks. They capture only an owned u64.
            unsafe {
                mtl_drawable.add_presented_handler(presented.as_ptr());
                cb.add_completed_handler(completed.as_ptr());
            }
"""
commit = "self.0.commit_pending(&mut st, Pending { value, cb, keep, drawable: Some(drawable.clone()), has_external_wait });"
patch(queue, [
    ("impl MetalQueue {", clock + "\nimpl MetalQueue {"),
    ("    pub(super) fn present_direct(", "    #[allow(unsafe_code)]\n    pub(super) fn present_direct("),
    ("            if !output.transaction {", hooks + "            if !output.transaction {"),
    (commit, """let submitted = lab_time();
            """ + commit + """
            eprintln!("LAB acquire {id} {:.9} {:.9} {}\\nLAB submit {id} {submitted:.9}",
                output.acquired.0, output.acquired.1, output.surface_id);"""),
])
