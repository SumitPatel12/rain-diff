use rain_git::parse_reader;
use sha2::{Digest, Sha256};
use std::hint::black_box;
use std::io::BufReader;
use std::time::Instant;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let parse = || parse_reader(BufReader::with_capacity(256 * 1024, black_box(&data[..])), 0).unwrap();
    let patch = parse();
    if args[2] == "rss" {
        drop(black_box(patch));
        return;
    }
    let mut hash = Sha256::new();
    let mut bytes = 0;
    let mut lines = 0;
    for f in &patch.files {
        lines += f.lines.len();
        bytes +=
            f.lines.capacity() * size_of::<rain_core::LineRec>() + f.text.capacity() + f.hunks.capacity() * size_of::<rain_core::Hunk>();
        hash.update(format!("{f:?}"));
    }
    hash.update(format!("{:?}{:?}", patch.meta, patch.formatting_only));
    drop(patch);
    let n: usize = args[2].parse().unwrap();
    drop(parse());
    let start = Instant::now();
    for _ in 0..n {
        drop(black_box(parse()));
    }
    println!(
        "{lines},{bytes},{:.3},{:x}",
        start.elapsed().as_secs_f64() * 1e6 / n as f64,
        hash.finalize()
    );
}
