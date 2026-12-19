"""Build isolated copies of the windowed Rain executable with a local Rune overlay."""
import subprocess, sys, os, shutil
from pathlib import Path
root = Path.cwd()
lab = root / "target/window-lab"
src = lab / "src"
rune = lab / "rune"
base = 'a441ccc'
def export(repo, rev, dest):
    dest.mkdir(parents=True, exist_ok=True)
    with subprocess.Popen(['git','-C',repo,'archive',rev], stdout=subprocess.PIPE) as p:
        subprocess.run(['tar','xf','-','-C',dest],stdin=p.stdout,check=True)
        assert p.wait()==0

if not rune.exists():
    dep = next((Path.home()/'.cargo/git/checkouts').glob('rune-*/341dce2'))
    export(dep,'341dce2',rune)
if not src.exists():
    export(root,base,src)
    cargo = src/'Cargo.toml'
    data = cargo.read_text()
    for name in ['rune','rune-kit','rune-mermaid']:
        prefix = name+' = { '
        data = data.replace(prefix+'git = "https://github.com/SumitPatel12/rune", rev = "341dce2b792e7a64b9d7cda644ce64ca1907a8a9"',prefix+f'path = "{rune}/crates/{name}"')
    cargo.write_text(data)
def build(name):
    target = lab/'cargo'
    subprocess.run(['cargo','build','--offline','--profile','quick','-p','rain'],cwd=src,env=dict(os.environ,CARGO_TARGET_DIR=str(target)),check=True)
    shutil.copy(target/'quick/Rain',lab/name)
