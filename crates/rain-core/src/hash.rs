use crate::diff::{FileDiff, Hunk, LineKind};

/// BLAKE3 of the diff with patch prefixes. Viewed marks expire when this changes.
pub fn diff_content_hash(f: &FileDiff) -> String {
    hash_lines(f, 0..f.line_count(), |kind| match kind {
        LineKind::Context => b' ',
        LineKind::Added => b'+',
        LineKind::Removed => b'-',
    })
    .to_hex()
    .to_string()
}

/// Hash a hunk from `f` using the numeric line kinds stored in viewed records.
/// The result encodes the first eight BLAKE3 bytes as a little-endian integer in hex.
pub fn hunk_content_hash(f: &FileDiff, hunk: &Hunk) -> String {
    let hash = hash_lines(f, hunk.lines.clone(), |kind| kind as u8);
    format!("{:016x}", u64::from_le_bytes(hash.as_bytes()[..8].try_into().unwrap()))
}

fn hash_lines(f: &FileDiff, lines: std::ops::Range<u32>, prefix: impl Fn(LineKind) -> u8) -> blake3::Hash {
    // Feed small hunks directly and batch larger ones in bounded storage.
    let chunk = if lines.len() < 64 { 0 } else { 64 * 1024 };
    let mut h = blake3::Hasher::new();
    let mut buf = Vec::with_capacity(chunk.min(f.text.len() + 2 * f.lines.len()));
    for i in lines {
        let kind = prefix(f.lines[i as usize].kind);
        let text = f.line_text(i).as_bytes();
        if !buf.is_empty() && buf.len() + text.len() + 2 > chunk {
            h.update(&buf);
            buf.clear();
        }
        if text.len() + 2 > chunk {
            h.update(&[kind]);
            h.update(text);
            h.update(b"\n");
            continue;
        }
        buf.push(kind);
        buf.extend_from_slice(text);
        buf.push(b'\n');
    }
    h.update(&buf);
    h.finalize()
}

/// Return up to seven characters of a commit ID, including for non-ASCII input.
pub fn short_sha(sha: &str) -> &str {
    sha.char_indices().nth(7).map_or(sha, |(i, _)| &sha[..i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::{FileDiffBuilder, FileStatus};

    #[test]
    fn short_sha_cuts_on_char_boundaries() {
        assert_eq!(short_sha("0123456789abcdef"), "0123456");
        assert_eq!(short_sha("abc"), "abc");
        assert_eq!(short_sha(""), "");
        assert_eq!(short_sha("ab\u{3000}cdefgh"), "ab\u{3000}cdef");
        assert_eq!(short_sha("ééééééééé"), "ééééééé");
    }

    fn file(kind: LineKind, text: &str) -> FileDiff {
        let mut b = FileDiffBuilder::new(0, "a", FileStatus::Modified);
        b.push_line(LineKind::Context, 1, 1, "x");
        b.push_line(kind, 2, 2, text);
        b.finish()
    }

    #[test]
    fn hash_tracks_kind_and_text() {
        let a = diff_content_hash(&file(LineKind::Added, "y"));
        assert_eq!(a.len(), 64);
        assert_eq!(a, diff_content_hash(&file(LineKind::Added, "y")));
        assert_ne!(a, diff_content_hash(&file(LineKind::Removed, "y")));
        assert_ne!(a, diff_content_hash(&file(LineKind::Added, "z")));
    }

    fn per_line(f: &FileDiff) -> String {
        let mut h = blake3::Hasher::new();
        for (i, rec) in f.lines.iter().enumerate() {
            h.update(&[match rec.kind {
                LineKind::Context => b' ',
                LineKind::Added => b'+',
                LineKind::Removed => b'-',
            }]);
            h.update(f.line_text(i as u32).as_bytes());
            h.update(b"\n");
        }
        h.finalize().to_hex().to_string()
    }

    #[test]
    fn hash_is_the_per_line_hash_across_chunks_and_long_lines() {
        let mut b = FileDiffBuilder::new(0, "a", FileStatus::Modified);
        let long = "x".repeat(200_000);
        let kinds = [LineKind::Context, LineKind::Added, LineKind::Removed];
        for n in 1..20_000u32 {
            let text = match n {
                7 | 9_000 => long.clone(),
                _ => format!("line {n} {}", "ab".repeat((n % 50) as usize)),
            };
            b.push_line(kinds[(n % 3) as usize], n, n, &text);
        }
        let f = b.finish();
        assert_eq!(diff_content_hash(&f), per_line(&f));
        for lines in [3..10, 7..18_000] {
            let mut old = blake3::Hasher::new();
            for i in lines.clone() {
                old.update(&[f.lines[i as usize].kind as u8]);
                old.update(f.line_text(i).as_bytes());
                old.update(b"\n");
            }
            let digest = old.finalize();
            let expected = u64::from_le_bytes(digest.as_bytes()[..8].try_into().unwrap());
            let hunk = Hunk { lines, ..Hunk::default() };
            assert_eq!(hunk_content_hash(&f, &hunk), format!("{expected:016x}"));
        }
        let empty = FileDiffBuilder::new(0, "e", FileStatus::Added).finish();
        assert_eq!(diff_content_hash(&empty), per_line(&empty));
    }
}
