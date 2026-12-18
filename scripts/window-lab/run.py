"""Run foreground Rain on macOS. Store only the instrumented events, never CLI credentials."""
import ctypes, os, random, subprocess, sys, tempfile
from pathlib import Path
root=Path.cwd()
lab=root/'target/window-lab'
clock=ctypes.CDLL('/System/Library/Frameworks/QuartzCore.framework/QuartzCore').CACurrentMediaTime
clock.restype=ctypes.c_double

def run(tier, name, output, short=False):
    with tempfile.TemporaryDirectory(dir=lab) as tmp:
        env=dict(os.environ,HOME=tmp,TMPDIR=tmp,LOCALAPPDATA=tmp)
        if short: env['START_ONLY']='1'
        args=[lab/name,'--clean','--repo',root/'fixtures/gen'/tier/'repo','HEAD','HEAD^']
        start=clock()
        p=subprocess.run(args, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=20, text=True)
        events=''.join(l+'\n' for l in p.stderr.splitlines() if l.startswith('LAB '))
        output.write_text(f'LAB start {start:.9f}\n'+events)
        if p.returncode or 'LAB review ' not in events or 'LAB present ' not in events:
            raise RuntimeError((p.returncode,p.stderr[-1500:]))
        print(output.name,events.count('LAB motion '),events.count('LAB present '),flush=True)
if __name__=='__main__':
    dest=lab/sys.argv[1]
    dest.mkdir(exist_ok=True)
    rand=random.Random(175)
    for i in range(int(os.getenv('ROUNDS',1))):
        for tier in os.getenv('TIERS','xl').split(','):
            for name in rand.sample(sys.argv[2:],len(sys.argv)-2):
                run(tier,name,dest/f'{tier}_{name}_{i}.log', 'SHORT' in os.environ or (tier=='l' and 'FULL' not in os.environ))
