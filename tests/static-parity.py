"""Compare decoded main DOM and metadata with a preserved independent build."""
import argparse
import re
from html.parser import HTMLParser
from pathlib import Path

class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.main = False
        self.head = False
        self.events = []
        self.metadata = []
    def handle_starttag(self, tag, attrs):
        if tag == "main": self.main = True
        if tag == "head": self.head = True
        if self.main:
            self.events.append(("start", tag, tuple(sorted((k, v) for k, v in attrs if k != "data-filter"))))
        if self.head and tag in ("meta", "link", "title"):
            self.metadata.append((tag, tuple(sorted((k, re.sub(r"^/wasm/[0-9a-f]{64}/style\.css$", "/style.css", v) if k == "href" and v else v) for k, v in attrs))))
    def handle_endtag(self, tag):
        if self.main: self.events.append(("end", tag))
        if tag == "main": self.main = False
        if tag == "head": self.head = False
    def handle_data(self, data):
        if self.main and data.strip(): self.events.append(("text", data))
        if self.head and data.strip(): self.metadata.append(("text", data))

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("baseline", type=Path)
parser.add_argument("candidate", type=Path)
args = parser.parse_args()
paths = sorted(p.relative_to(args.baseline) for p in args.baseline.rglob("index.html"))
assert len(paths) == 18
assert paths == sorted(p.relative_to(args.candidate) for p in args.candidate.rglob("index.html"))
for path in paths:
    before, after = Page(), Page()
    before.feed((args.baseline / path).read_text())
    after.feed((args.candidate / path).read_text())
    assert before.events == after.events, (path, "main DOM differs", next(((a,b) for a,b in zip(before.events,after.events) if a!=b),None))
    assert sorted(before.metadata, key=repr) == sorted(after.metadata, key=repr), (path, "metadata differs", [v for v in before.metadata if v not in after.metadata], [v for v in after.metadata if v not in before.metadata])
print("18/18 routes: decoded DOM and metadata match baseline")
