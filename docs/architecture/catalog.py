"""Refresh the offline source catalog from the repository root with Python 3.11+."""
import json
import re
import tomllib
from pathlib import Path

catalog = {}
for member in tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["members"]:
    root = Path(member)
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    modules = {}
    for file in sorted((root / "src").rglob("*.rs")):
        rel = file.relative_to(root / "src")
        if "tests" in rel.parts or rel.name == "tests.rs":
            continue
        lines = file.read_text().splitlines()
        models = []
        for i, line in enumerate(lines):
            match = re.match(r"^(?:pub(?:\([^)]+\))? )?(?:enum|struct) (\w+)", line)
            if not match:
                continue
            start = end = i
            while start and lines[start-1].startswith(("///", "#[")):
                start -= 1
            if line.endswith("{"):
                end = lines.index("}", i+1)
            elif not line.endswith((";", "}")):
                raise ValueError((file, line))
            models.append([match[1], i+1, "\n".join(lines[start:end+1])])
        modules[str(rel)] = models
    catalog[root.name] = dict(root=member, deps=sorted(manifest.get("dependencies", {})), modules=modules)
Path(__file__).with_name("catalog.js").write_text(
    "// Generated with python3 docs/architecture/catalog.py\nconst catalog = "
    + json.dumps(catalog, ensure_ascii=False, indent=1) + ";\n")
print(sum(len(m) for c in catalog.values() for m in c["modules"].values()), "declarations")
