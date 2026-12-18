"""Summarize one run per process, preserving pairing. Print JSON for the HTML report."""
from collections import defaultdict
import json
from statistics import median
import sys

def metrics(r):
    result = {k:r[k] for k in ['git','first','jump','alloc','builds','enter','cpu_first']}
    result.update(prep=r['loaded']-r['git'], install=r['installed']-r['loaded'],
                  paint=r['cpu_first']-r['installed'], gpu=r['first']-r['cpu_first'])
    for key in ['index','rss','expanded','scroll_rss','end_rss','peak']:
        result[key] = r[key]/2**20
    for key in ['cpu','submit']:
        assert len(r[key]) in (100, 500)
        result[key+'50'] = median(r[key])
        result[key+'95'] = sorted(r[key])[len(r[key])*95//100-1]
    for q in ['e','account0','RainMissingQ87','service']:
        queries = [s for s in r['scans'] if s[0]==q]
        assert len(queries)==5
        result[q] = median(s[1] for s in queries)
        result[q+'Frame'] = median(s[2] for s in queries)
    return result

groups = defaultdict(lambda:defaultdict(dict))
checks = {}
with open(sys.argv[1]) as f:
    for r in map(json.loads, f):
        tier=r['tier']
        control=[r[k] for k in ['files','lines','rows','delta','content','image','scrolled']]
        control.extend((s[0],s[3],s[4]) for s in r['scans'])
        assert checks.setdefault(tier, control) == control
        runs=groups[tier][r['variant']]
        assert r['run'] not in runs
        runs[r['run']] = metrics(r)
summary={}
for tier, variants in groups.items():
    summary[tier]={}
    for name, runs in variants.items():
        values={}
        for metric in next(iter(runs.values())):
            data=[row[metric] for row in runs.values()]
            wins=sum(row[metric]<variants['base'][i][metric] for i,row in runs.items() if i in variants['base'])
            values[metric]=[round(x,5) for x in (median(data),min(data),max(data),wins)]
        summary[tier][name]=values
print(json.dumps(summary,separators=(',',':')))
