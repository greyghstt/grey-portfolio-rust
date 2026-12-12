"""Reject replacing/removing a previously published stable asset URL.

New public images/fonts/SVGs must use a new filename when bytes change.
The pre-versioned style.css compatibility alias is excluded: no new HTML
references it, and active styles now live in a content-addressed bundle.
"""
import argparse
from pathlib import Path
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("previous",type=Path)
p.add_argument("candidate",type=Path)
a=p.parse_args()
checked=0
for old in sorted(a.previous.rglob("*")):
    if not old.is_file():
        continue
    rel=old.relative_to(a.previous)
    if rel.parts[0]=="wasm" or rel.suffix==".html" or rel.as_posix() in {"boot.js","style.css","robots.txt","sitemap.xml"}:
        continue
    new=a.candidate/rel
    assert new.is_file() and old.read_bytes()==new.read_bytes(), f"Stable asset replaced or removed: {rel}; publish a new filename and retain the old file."
    checked+=1
print(f"Stable assets: {checked} unchanged paths")
