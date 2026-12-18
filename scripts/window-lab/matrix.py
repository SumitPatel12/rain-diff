"""Build the eight matched window configurations."""
from overlay import *
changes={'early':['rain-app/src/lib.rs','rain-app/src/app/mod.rs','rain-cli/src/launch.rs'],
         'git':['rain-git/src/repo.rs'],'gutter':['rain-diffview/src/view.rs']}
subprocess.run([sys.executable,here/'instrument.py',rune],check=True)
runtime()
for variant in sys.argv[1:] or ['base','double','early','git','early+git','gutter','early+git+gutter','wide']:
    for change, paths in changes.items():
        for rel in paths:
            name='crates/'+rel
            revision = 'b3d90d3' if change in variant.split('+') else base
            data = subprocess.check_output(['git', 'show', revision + ':' + name])
            path=src/name
            if path.read_bytes()!=data:
                path.write_bytes(data)
    app()
    # Isolate source overlays from any existing Cargo artifacts for another checkout.
    for paths in changes.values():
        for rel in paths:
            (src/'crates'/rel).touch()
    if variant=='wide':
        edit(src/'crates/rain-diffview/src/view.rs','.virtual_overscan(0.25, 0.0)', '.virtual_overscan(0.50, 0.0)')
    if variant=='double':
        edit(src/'crates/rain-app/src/lib.rs','.chrome(CHROME)', '.frame_latency(1).chrome(CHROME)')
    build(variant)
    assert (b"--diff-algorithm=myers" in (lab/variant).read_bytes()) == ('git' in variant.split('+'))
