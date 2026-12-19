//! What a diff changes once whitespace is ignored, from the hunks alone (the same comparison as
//! `git diff -w`): within each run of removed/added lines, removed and added lines are paired in
//! order by a hash of their non-whitespace text, so a reordered line is a real change.

use std::collections::HashSet;

use rain_core::formatting::formatting_only;
use rain_core::{FileDiff, LineKind};

/// Past this many removed × added lines (of those found on both sides) in one run, the run is not
/// paired: every line in it is real.
pub const PAIR_CELLS: usize = 1 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ws {
    /// Added plus removed lines.
    pub changed: u32,
    /// Changed lines left once whitespace-only pairs are matched (a rewritten line counts once).
    pub real: u32,
    /// Removed/added pairs that differ only in whitespace.
    pub matched: u32,
    /// Lines of runs that are the same code re-wrapped over other lines, which no pair matched.
    pub rewrapped: u32,
    /// Where the first real change is: its new line, else its old line.
    pub real_line: Option<u32>,
}

/// Languages where leading whitespace is syntax (Python blocks, YAML nesting, Makefile tabs).
pub fn indent_sensitive(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let ext = name.rfind('.').map_or("", |at| &name[at + 1..]).to_ascii_lowercase();
    matches!(name, "Makefile" | "makefile" | "GNUmakefile" | "Snakefile")
        || matches!(
            ext.as_str(),
            "py" | "pyi"
                | "pyw"
                | "yaml"
                | "yml"
                | "mk"
                | "sass"
                | "pug"
                | "jade"
                | "haml"
                | "slim"
                | "coffee"
                | "nim"
                | "fs"
                | "fsi"
                | "fsx"
                | "elm"
                | "hs"
        )
}

/// A hash of the line's non-whitespace characters, and of its indentation when that is syntax.
fn squash(s: &str, keep_indent: bool) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if keep_indent {
        s[..s.len() - s.trim_start().len()].hash(&mut h);
    }
    for c in s.chars().filter(|c| !c.is_whitespace()) {
        c.hash(&mut h);
    }
    h.finish()
}

/// Pair equal lines in order. Oversized runs keep every line as a real change.
fn pair(a: &[u64], b: &[u64]) -> Vec<(usize, usize)> {
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let tail = a[head..]
        .iter()
        .rev()
        .zip(b[head..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let mut out: Vec<(usize, usize)> = (0..head).map(|i| (i, i)).collect();
    out.extend((0..tail).map(|i| (a.len() - 1 - i, b.len() - 1 - i)));
    let (a_mid, b_mid) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    if a_mid.is_empty() || b_mid.is_empty() {
        return out;
    }
    // Only lines found on both sides can pair; a plain rewrite then needs no table at all.
    let (in_a, in_b): (HashSet<u64>, HashSet<u64>) = (a_mid.iter().copied().collect(), b_mid.iter().copied().collect());
    let xi: Vec<usize> = (0..a_mid.len()).filter(|&i| in_b.contains(&a_mid[i])).collect();
    let yi: Vec<usize> = (0..b_mid.len()).filter(|&j| in_a.contains(&b_mid[j])).collect();
    if xi.is_empty() {
        return out;
    }
    if xi.len().saturating_mul(yi.len()) > PAIR_CELLS {
        return Vec::new();
    }
    let x: Vec<u64> = xi.iter().map(|&i| a_mid[i]).collect();
    let y: Vec<u64> = yi.iter().map(|&j| b_mid[j]).collect();
    let w = y.len() + 1;
    let mut t = vec![0u32; (x.len() + 1) * w];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            t[i * w + j] = if x[i] == y[j] {
                t[(i + 1) * w + j + 1] + 1
            } else {
                t[(i + 1) * w + j].max(t[i * w + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < x.len() && j < y.len() {
        if x[i] == y[j] {
            out.push((head + xi[i], head + yi[j]));
            (i, j) = (i + 1, j + 1);
        } else if t[(i + 1) * w + j] >= t[i * w + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// A removed or added line: its squashed hash, its line number, its index in the file's lines.
type Run = Vec<(u64, u32, u32)>;

/// Count whitespace edits and real changes, keeping the first real line for navigation.
pub fn analyse(f: &FileDiff) -> Ws {
    let keep_indent = indent_sensitive(&f.path);
    let mut out = Ws::default();
    let (mut removed, mut added): (Run, Run) = (Vec::new(), Vec::new());
    for h in &f.hunks {
        let (mut first_added, mut first_removed) = (None, None);
        let mut flush = |removed: &mut Run, added: &mut Run, out: &mut Ws| {
            if removed.is_empty() && added.is_empty() {
                return;
            }
            let old_hashes: Vec<u64> = removed.iter().map(|r| r.0).collect();
            let new_hashes: Vec<u64> = added.iter().map(|a| a.0).collect();
            let (mut removed_matches, mut added_matches) = (vec![false; old_hashes.len()], vec![false; new_hashes.len()]);
            let pairs = pair(&old_hashes, &new_hashes);
            let (added_count, removed_count) = (added.len() - pairs.len(), removed.len() - pairs.len());
            for (r, a) in pairs {
                (removed_matches[r], added_matches[a]) = (true, true);
                // An identical pair is a line moved within the run, not a whitespace edit.
                out.matched += u32::from(f.line_text(removed[r].2) != f.line_text(added[a].2));
            }
            let lines = |run: &Run| run.first().map_or(0..0, |l| l.2..l.2 + run.len() as u32);
            let (rl, al) = (lines(removed), lines(added));
            let together = rl.end == al.start && removed.last().map(|l| l.2 + 1) == Some(rl.end);
            if added_count + removed_count > 0 && together && formatting_only(f, rl, al) {
                out.rewrapped += (added_count + removed_count) as u32;
            } else {
                out.real += added_count.max(removed_count) as u32;
                first_added = first_added.or_else(|| added_matches.iter().position(|m| !m).map(|i| added[i].1));
                first_removed = first_removed.or_else(|| removed_matches.iter().position(|m| !m).map(|i| removed[i].1));
            }
            removed.clear();
            added.clear();
        };
        for i in h.lines.clone() {
            let rec = &f.lines[i as usize];
            let (run, number) = match rec.kind {
                LineKind::Added => (&mut added, rec.new),
                LineKind::Removed => (&mut removed, rec.old),
                LineKind::Context => {
                    flush(&mut removed, &mut added, &mut out);
                    continue;
                }
            };
            out.changed += 1;
            run.push((squash(f.line_text(i), keep_indent), number, i));
        }
        flush(&mut removed, &mut added, &mut out);
        out.real_line = out.real_line.or(first_added).or(first_removed);
    }
    out
}

#[cfg(test)]
mod tests {
    use rain_core::{FileDiffBuilder, FileStatus};

    use super::*;

    #[test]
    fn whitespace_pairs_cancel_and_a_rewrite_counts_once() {
        let mut b = FileDiffBuilder::new(0, "a.cs", FileStatus::Modified);
        b.push_hunk(1, 4, 1, 4, "");
        b.push_line(LineKind::Removed, 1, 0, "    int x = 1;");
        b.push_line(LineKind::Removed, 2, 0, "  int y;");
        b.push_line(LineKind::Removed, 3, 0, "int z = 3;");
        b.push_line(LineKind::Added, 0, 1, "\tint x = 1;");
        b.push_line(LineKind::Added, 0, 2, "\tint  y;");
        b.push_line(LineKind::Added, 0, 3, "int z = 4;");
        b.push_line(LineKind::Context, 4, 4, "}");
        let w = analyse(&b.finish());
        assert_eq!(
            w,
            Ws {
                changed: 6,
                real: 1,
                matched: 2,
                rewrapped: 0,
                real_line: Some(3)
            }
        );

        let mut b = FileDiffBuilder::new(0, "b.cs", FileStatus::Modified);
        b.push_hunk(1, 1, 1, 1, "");
        b.push_line(LineKind::Removed, 1, 0, "a  b");
        b.push_line(LineKind::Added, 0, 1, "a b");
        assert_eq!(analyse(&b.finish()).real, 0);
    }

    #[test]
    fn a_reorder_is_a_real_change() {
        let mut b = FileDiffBuilder::new(0, "Pay.cs", FileStatus::Modified);
        b.push_hunk(1, 2, 1, 2, "");
        b.push_line(LineKind::Removed, 1, 0, "checkAuth();");
        b.push_line(LineKind::Removed, 2, 0, "doWork();");
        b.push_line(LineKind::Added, 0, 1, "doWork();");
        b.push_line(LineKind::Added, 0, 2, "checkAuth();");
        let w = analyse(&b.finish());
        assert_eq!((w.matched, w.real), (0, 1));

        let mut b = FileDiffBuilder::new(0, "Pay.cs", FileStatus::Modified);
        b.push_hunk(1, 2, 1, 2, "");
        b.push_line(LineKind::Removed, 1, 0, "checkAuth();");
        b.push_line(LineKind::Context, 2, 1, "doWork();");
        b.push_line(LineKind::Added, 0, 2, "  checkAuth();");
        assert_eq!(analyse(&b.finish()).real, 2, "a line moved past context");
    }

    #[test]
    fn indentation_is_real_where_it_is_syntax() {
        let hunk = |path: &str| {
            let mut b = FileDiffBuilder::new(0, path, FileStatus::Modified);
            b.push_hunk(1, 2, 1, 2, "");
            b.push_line(LineKind::Context, 1, 1, "if x:");
            b.push_line(LineKind::Removed, 2, 0, "    return x");
            b.push_line(LineKind::Added, 0, 2, "return x");
            analyse(&b.finish()).real
        };
        assert_eq!(hunk("app/a.py"), 1);
        assert_eq!(hunk("ci/build.yml"), 1);
        assert_eq!(hunk("Makefile"), 1);
        assert_eq!(hunk("src/a.ts"), 0);
    }

    #[test]
    fn a_rewrapped_call_is_not_a_real_change_where_layout_is_free() {
        let hunk = |path: &str, extra: bool| {
            let mut b = FileDiffBuilder::new(0, path, FileStatus::Modified);
            b.push_hunk(1, 2, 1, 6, "");
            b.push_line(LineKind::Removed, 1, 0, "    let order = Order::new(customer, items, shipping);");
            b.push_line(LineKind::Added, 0, 1, "    let order = Order::new(");
            b.push_line(LineKind::Added, 0, 2, "        customer,");
            b.push_line(LineKind::Added, 0, 3, "        items,");
            b.push_line(
                LineKind::Added,
                0,
                4,
                if extra { "        shipping, gift," } else { "        shipping," },
            );
            b.push_line(LineKind::Added, 0, 5, "    );");
            b.push_line(LineKind::Context, 2, 6, "    order.save();");
            let w = analyse(&b.finish());
            (w.changed, w.real, w.rewrapped)
        };
        assert_eq!(hunk("src/shop.rs", false), (6, 0, 6));
        assert_eq!(hunk("src/shop.rs", true), (6, 5, 0), "one more argument is a real change");
        assert_eq!(hunk("app/shop.py", false), (6, 5, 0));
        assert_eq!(hunk("notes.txt", false), (6, 5, 0));
    }

    #[test]
    fn a_run_too_big_to_pair_is_real() {
        let n = 1100u32;
        let mut b = FileDiffBuilder::new(0, "big.cs", FileStatus::Modified);
        b.push_hunk(1, n, 1, n, "");
        for i in 0..n {
            b.push_line(LineKind::Removed, i + 1, 0, &format!("x{i};"));
        }
        for i in 0..n {
            b.push_line(LineKind::Added, 0, i + 1, &format!("x{};", (i + 1) % n));
        }
        let t0 = std::time::Instant::now();
        let w = analyse(&b.finish());
        assert!(t0.elapsed().as_millis() < 500);
        assert_eq!((w.matched, w.real), (0, n));
    }
}
