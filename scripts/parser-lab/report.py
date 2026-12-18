"""Check trial invariants and print the guide's two HTML tables."""
import csv
from collections import defaultdict
from statistics import median
import sys

groups = defaultdict(dict)
variants = ("base", "borrow", "reserve", "loose")
with open(sys.argv[1]) as data:
    for row in csv.DictReader(data):
        key = (row["variant"], int(row["round"]))
        case = groups[row["case"]]
        assert key not in case
        case[key] = row

def table(head, rows):
    print('<div class="scroll"><table><thead><tr>')
    print(''.join(f'<th>{h}</th>' for h in head))
    print('</tr></thead><tbody>')
    for row in rows:
        print('<tr>' + ''.join(f'<td>{cell}</td>' for cell in row) + '</tr>')
    print('</tbody></table></div>')

times, memory = [], []
assert set(groups) == {"history", "added", "huge", "mixed", "small", "medium"}
for name, rows in groups.items():
    assert len(rows) == 44
    assert len({(r["sha256"], r["lines"]) for r in rows.values()}) == 1
    values = {}
    for v in variants:
        runs = [rows[v, i] for i in range(1, 12)]
        samples = [float(r["us"]) for r in runs]
        values[v] = median(samples)
        if v == "base":
            base = samples
        if v == "borrow":
            wins = sum(x < y for x, y in zip(samples, base))
        rss = [int(r["peak_rss_bytes"]) for r in runs if r["peak_rss_bytes"]]
        capacity, = {int(r["capacity_bytes"]) for r in runs}
        memory.append([name, v, f"{capacity:,}", f"{median(rss)/2**20:.3f}" if rss else "—",
                       f"{min(samples):,.2f} – {max(samples):,.2f}"])
    delta = 100 * (values["borrow"] / values["base"] - 1)
    times.append([name, f"{int(runs[0]['lines']):,}", *(f"{n:,.2f}" for n in values.values()),
                  f"{delta:+.1f}%", f"{wins}/11"])
table(["Case", "Lines", "Base", "Borrow", "Reserve", "Loose", "Borrow Δ", "Wins"], times)
print("<details><summary>Memory and timing ranges · all variants</summary>")
table(["Case", "Variant", "Capacity (B)", "Median peak RSS (MiB)", "Min – max (µs)"], memory)
print("</details>")
