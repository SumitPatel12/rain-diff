"""Run from the workspace root on macOS. Each sample gets a fresh application and GPU."""
import json
import os
from pathlib import Path
import random
import re
import subprocess
import sys

root = Path.cwd()
lab = root / "target/review-lab"
from matrix import variants, followup
long = '--long' in sys.argv
variants = [a for a in sys.argv[1:] if a != '--long'] or (followup if long else variants)
randomizer = random.Random(303)
reference = {}
for i in range(int(os.environ.get("ROUNDS", 7))):
    for tier in (("xl",) if long else ("l", "xl")):
        for name in randomizer.sample(variants, len(variants)):
            env = dict(os.environ, RAIN_LAB_DIR=str(root / "fixtures/gen" / tier))
            proc = subprocess.run(["/usr/bin/time", "-l", lab / (name + (".long" if long else "")), "--exact", "tests::review_probe::measured_review",
                                   "--nocapture"], env=env, capture_output=True, text=True, timeout=120)
            if proc.returncode or 'LAB {' not in proc.stdout:
                raise RuntimeError((proc.stdout, proc.stderr))
            row = json.loads(proc.stdout.split("LAB ", 1)[1].splitlines()[0])
            peak = int(re.search(r"(\d+)\s+maximum resident set size", proc.stderr)[1])
            row.update(tier=tier, variant=name, run=i+1, peak=peak)
            control = [row[k] for k in ("content", "lines", "files", "rows", "delta", "image", "scrolled")]
            control.extend((q, hits, signature) for q, _, _, hits, signature in row["scans"])
            if reference.setdefault(tier, control) != control:
                raise ValueError((tier, name, "content, layout, movement, rendering or search mismatch"))
            print(json.dumps(row, separators=(',', ':')),flush=True)
            print(i+1, tier, name, round(row['first']), row['image'], row['scrolled'],file=sys.stderr,flush=True)
