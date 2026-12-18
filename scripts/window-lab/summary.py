"""Rebuild display and load metrics from the lab's marker-only traces."""
import json, math, sys, gzip
from pathlib import Path
from statistics import median as med
from collections import defaultdict
def p95(v): return sorted(v)[math.ceil(.95*len(v))-1]

def analyze(lines):
    e=defaultdict(list)
    for line in lines:
        prefix, key, *values=line.split()
        assert prefix=='LAB'
        e[key].append(values)
    def t(key): return float(e[key][0][0])
    def mapping(key): return {int(i):float(v) for i,v,*_ in e[key]}
    tags=mapping('tag')
    gpu={int(i):(float(a),float(b)) for i,a,b in e['gpu']}
    acquire={int(i):float(b)-float(a) for i,a,b,_ in e['acquire']}
    submit=mapping('submit')
    display=mapping('present')
    ids={}
    for i,at in sorted(display.items(),key=lambda kv:kv[1]):
        if at>0: ids.setdefault(int(tags[i])-1,i)
    assert t('installed')<=t('view')<=submit[ids[0]]<=display[ids[0]]<t('review')
    start=t('start')
    result={k:t(k)-start for k in ['main','run','load','setup','patch','numstat','diff','loaded','install','installed','view']}
    result.update(first=min(x for x in display.values() if x>0)-start, ready=display[ids[0]]-start,
                  git=t('diff')-t('load'),prepare=t('loaded')-t('diff'),handoff=t('install')-t('loaded'),
                  installing=t('installed')-t('install'),draw=submit[ids[0]]-t('installed'),
                  displaying=display[ids[0]]-submit[ids[0]],worker=t('loaded')-t('load'))
    counts={}
    if e['tick']:
        ticks=mapping('tick')
        assert len(ticks)==len(e['motion'])==130 and not e['missed']
        offsets=[float(x) for _,x,_ in e['offset']]
        assert abs(offsets[-1]-offsets[0]-7800)<1, (offsets[0],offsets[-1])
        frames=defaultdict(list)
        shown=[]
        for step,at,before,through,commits in e['motion']:
            n=int(step)
            if n<=10: continue
            end=float(at)
            cpu=float(through)
            frames['runtime'].append(cpu)
            frames['commit' if int(commits) else 'reuse'].append(cpu)
            frames['pre'].append(float(before))
            frames['motion'].append(cpu-float(before))
            frames['dispatch'].append(end-cpu-ticks[n])
            if n not in ids: continue
            i=ids[n]
            g,h=gpu[i]
            assert end<=submit[i]<=display[i]
            shown.append(display[i])
            frames['acquire'].append(acquire[i])
            frames['encode'].append(submit[i]-end)
            frames['gpu'].append(h-g)
            frames['after'].append(display[i]-h)
            frames['queue'].append(display[i]-submit[i])
            frames['latency'].append(display[i]-ticks[n])
            frames['wheel'].append(display[i]-end+cpu)
            frames['wheelCommit' if int(commits) else 'wheelReuse'].append(display[i]-end+cpu)
        frames['spacing']=[b-a for a,b in zip(shown,shown[1:])]
        assert min(frames['spacing'])>0
        for key, values in frames.items():
            result[key]=med(values)
            result[key+'95']=p95(values)
        counts=dict(shown=len(shown),commits=len(frames['commit']),long=sum(t>.0251 for t in frames['spacing']))
    return dict(**{k:round(v*1000,4) for k,v in result.items()},**counts),e['review'][0][1:]

def summarize(logs):
    controls={}
    groups=defaultdict(list)
    for name,lines in sorted(logs.items()):
        tier,variant,run=Path(name).stem.split('_')
        row,signature=analyze(lines)
        assert controls.setdefault(tier,signature)==signature
        groups[tier+' '+variant].append(row)
    for name, rows in groups.items():
        data={k:round(med([r[k] for r in rows]),3) for k in rows[0]}
        print(name,len(rows),json.dumps(data))
if __name__=='__main__':
    source=Path(sys.argv[1])
    if source.is_dir():
        logs={p.name:p.read_text().splitlines() for p in source.glob('*.log')}
        if len(sys.argv)>2:
            with gzip.open(sys.argv[2],'wt') as f: json.dump(logs,f)
    else:
        with gzip.open(source,'rt') as f: logs=json.load(f)
    summarize(logs)
