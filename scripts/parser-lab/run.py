"""Run from the repository root. stdout is CSV. No worktree edits."""
import csv
import os
from pathlib import Path
import random
import re
import shutil
import subprocess
import sys
import tempfile

baseline = "cf52adf5162a05d92480d4cff4be5a3a6e249435"
candidate = "ca422e8778a18555e63abc247384876e107f5f46"


def candidate_file(path):
    return subprocess.check_output(["git", "show", f"{candidate}:crates/rain-git/{path}"])


def added(n, line):
    return f"--- /dev/null\n+++ b/new.rs\n@@ -0,0 +1,{n} @@\n".encode() + line * n


lab = Path(__file__).resolve().parent
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow("round,variant,case,lines,capacity_bytes,peak_rss_bytes,us,sha256".split(","))
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    with subprocess.Popen(["git", "archive", baseline], stdout=subprocess.PIPE) as archive:
        subprocess.run(["tar", "-xf", "-", "-C", tmp], stdin=archive.stdout, check=True)
        assert archive.wait() == 0
    crate = root / "crates/rain-git"
    (crate / "examples").mkdir(exist_ok=True)
    shutil.copy(lab / "probe.rs", crate / "examples/probe.rs")
    (crate / "tests/patches.rs").write_bytes(candidate_file("tests/patches.rs"))
    src = crate / "src/parse.rs"
    base = src.read_text()
    borrow = candidate_file("src/parse.rs").decode()
    assert borrow[borrow.index("struct Cur"):] == base[base.index("struct Cur"):]
    reserve = base.replace("c.b.push_hunk(", """if oc.min(nc) == 0 && oc.max(nc) <= 65536 && c.b.file_mut().lines.is_empty() {
                    c.b.reserve(oc.max(nc) as usize, 0);
                }
                c.b.push_hunk(""")
    loose = base.replace("        f.lines.shrink_to_fit();\n        f.text.shrink_to_fit();", "")
    variants = dict(base=base, reserve=reserve, loose=loose, borrow=borrow)
    assert len(set(variants.values())) == len(variants)
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"))
    for name, code in variants.items():
        if name == "borrow":
            with (crate / "Cargo.toml").open("a") as manifest:
                manifest.write('\n[dependencies.memchr]\nversion = "=2.8.3"\n')
        src.write_text(code)
        for command in (["test", "--lib", "--tests"], ["build", "--example", "probe"]):
            subprocess.run(["cargo", *command, "--offline", "--release", "-p", "rain-git"],
                           cwd=root, env=env, check=True, stdout=sys.stderr)
        shutil.copy(root / "target/release/examples/probe", root / name)

    history = root / "history.patch"
    history.write_bytes(subprocess.check_output(["git", "diff", "--no-ext-diff", "--no-textconv",
                                                  baseline + "~40", baseline, "--", "crates"]))
    cases = {"history": (history, 5), "small": (root / "fixtures/s.patch", 500),
             "medium": (root / "fixtures/m.patch", 30)}
    for name, data, count in [
        ("added", added(50000, b"+    let answer = lookup(key);\n"), 4),
        ("huge", added(1000000, b"+    let answer = lookup(key);\n"), 1),
        ("mixed", added(20000, "+\t界🙂\r\n".encode()) + b"--- a/x\n+++ b/x\n@@ -1 +1 @@\n-\xff\n+" + b"x"*300000, 8)]:
        path = root / (name + ".patch")
        path.write_bytes(data)
        cases[name] = path, count
    hashes = {}
    rng = random.Random(42)
    for i in range(11):
        for case, (path, n) in cases.items():
            for variant in rng.sample(list(variants), len(variants)):
                row = subprocess.check_output([root / variant, path, str(n)], text=True).strip().split(",")
                if hashes.setdefault(case, row[-1]) != row[-1]:
                    raise ValueError((case, variant, "output mismatch"))
                rss = ""
                if sys.platform == "darwin":
                    proc = subprocess.run(["/usr/bin/time", "-l", root / variant, path, "rss"],
                                          capture_output=True, text=True, check=True)
                    rss = re.search(r"(\d+)\s+maximum resident set size", proc.stderr)[1]
                out.writerow([i + 1, variant, case, *row[:2], rss, *row[2:]])
                sys.stdout.flush()
