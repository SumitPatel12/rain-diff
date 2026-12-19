"""Build isolated optimized test executables using an archived baseline and selected source overlays."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys

root = Path.cwd()
lab = root / 'target/review-lab'
src = lab / 'src'
target = root / 'target/quick-lab'
base = '9728169ce727005695921335580c8743602d9648'
trials = 'ad2de06e365e1b53670f7609fe9f0a5fcee5dc1e'
folds = 'a7f388da1e44f7816c6fc9cce66177c5c868563d'
features = {
    'folds': ['crates/rain-app/src/app/mod.rs'],
    'layout': ['crates/rain-diffview/src/state.rs'],
    'render': ['crates/rain-diffview/src/view.rs'],
    'search': ['crates/rain-app/src/app/find.rs', 'crates/rain-app/Cargo.toml', 'Cargo.lock'],
    'load': ['crates/rain-app/src/load.rs'],
}
if not (src / 'Cargo.toml').exists():
    src.mkdir(parents=True, exist_ok=True)
    with subprocess.Popen(['git','archive',base], stdout=subprocess.PIPE) as p:
        subprocess.run(['tar','xf','-','-C',src],stdin=p.stdout,check=True)
        assert p.wait()==0

def update(path, data):
    if not path.exists() or path.read_bytes()!=data:
        path.write_bytes(data)

mod = 'crates/rain-app/src/tests/mod.rs'
def original(path):
    return subprocess.check_output(['git','show',base+':'+path])

update(src / mod, original(mod)+b'\nmod review_probe;\n')
from matrix import variants, followup
long = '--long' in sys.argv
probe = (Path(__file__).parent / 'probe.rs').read_bytes()
if long:
    probe = probe.replace(b'capacity(100)', b'capacity(500)').replace(b'in 0..110', b'in 0..510').replace(b'delta - 6000.', b'delta - 30000.')
update(src / Path(mod).parent / 'review_probe.rs',probe)
for name in ([a for a in sys.argv[1:] if a != '--long'] or (followup if long else variants)):
    selected = set(name.split('+')) if name != 'base' else set()
    margin = b'0.16' if 'narrow' in selected else b'0.21' if 'middle' in selected else None
    selected.difference_update({'narrow','middle'})
    assert selected <= features.keys()
    for feature, paths in features.items():
        for path in paths:
            revision = (folds if feature == 'folds' else trials) if feature in selected else base
            data = subprocess.check_output(['git', 'show', revision+':'+path])
            if feature == 'layout' and 'folds' in selected:
                if 'layout' in selected:
                    data = subprocess.check_output(['git','show', folds+':'+path])
                else:
                    changes = subprocess.check_output(['git','diff',trials,folds,'--',path])
                    # Apply only the initial-fold hunks to the original dense side index.
                    import tempfile
                    with tempfile.TemporaryDirectory() as tmp:
                        file = Path(tmp)/path
                        file.parent.mkdir(parents=True)
                        file.write_bytes(data)
                        subprocess.run(['git','apply','--no-index'], input=changes, cwd=tmp, check=True)
                        data = file.read_bytes()
            if margin and feature == 'render':
                assert data.count(b'.virtual_overscan(0.25, 0.0)') == 1
                data = data.replace(b'.virtual_overscan(0.25, 0.0)',b'.virtual_overscan('+margin+b', 0.0)')
            update(src / path, data)
    output = subprocess.check_output(['cargo','test','--offline','--locked','--profile','quick','-p','rain-app',
                                      '--lib','--no-run','--message-format=json-render-diagnostics'],
                                     cwd=src,env=dict(os.environ,CARGO_TARGET_DIR=str(target)),text=True)
    binaries=[j['executable'] for j in map(json.loads,output.splitlines()) if j.get('executable')]
    assert len(binaries)==1
    shutil.copy(binaries[0],lab / (name + ('.long' if long else '')))
