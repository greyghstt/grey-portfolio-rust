"""Verify production canonical/hreflang, sitemap and every local resource link."""
import argparse
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit, unquote
import xml.etree.ElementTree as ET

parser = argparse.ArgumentParser()
parser.add_argument("root", type=Path)
parser.add_argument("--origin", default="https://portfolio.greyghst.my.id")
a = parser.parse_args()
root = a.root.resolve()
class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = []
        self.links = []
        self.meta = {}
        self.canonical = []
        self.alternate = {}
    def handle_starttag(self, tag, attrs):
        d = dict(attrs)
        if d.get("id"): self.ids.append(d["id"])
        for key in ("href", "src"):
            if d.get(key): self.links.append(d[key])
        if tag == "meta" and d.get("name"): self.meta[d["name"]] = d.get("content")
        if tag == "link" and d.get("rel") == "canonical": self.canonical.append(d["href"])
        if tag == "link" and d.get("rel") == "alternate": self.alternate[d["hreflang"].lower()] = d["href"]

pages = {}
for f in root.rglob("*.html"):
    p = Page()
    p.feed(f.read_text())
    assert len(p.ids) == len(set(p.ids)), f
    pages[f] = p
routes = {("/" + f.relative_to(root).as_posix().removesuffix("index.html")): p for f, p in pages.items() if f.name == "index.html"}
assert len(routes) == 18 and len(pages) == 19
for route, page in routes.items():
    assert page.canonical == [a.origin + route], route
    assert page.meta["robots"] == "index, follow", route
    en = route[3:] if route.startswith("/id/") else route
    assert page.alternate == {"en": a.origin + en, "id": a.origin + "/id" + en}, route
assert pages[root / "404.html"].meta["robots"] == "noindex, nofollow"
ns = {"s": "http://www.sitemaps.org/schemas/sitemap/0.9"}
locs = [x.text for x in ET.parse(root / "sitemap.xml").findall("s:url/s:loc", ns)]
assert len(locs) == 18 and set(locs) == {a.origin + r for r in routes}
assert f"Sitemap: {a.origin}/sitemap.xml" in (root / "robots.txt").read_text()
checked = 0
for f, page in pages.items():
    for link in page.links:
        u = urlsplit(link)
        if u.scheme or u.netloc: continue
        if not u.path and not u.fragment: continue
        dest = (root / unquote(u.path.lstrip("/")) if u.path.startswith("/") else f.parent / unquote(u.path)) if u.path else f
        if dest.is_dir(): dest /= "index.html"
        dest = dest.resolve()
        assert dest.is_relative_to(root) and dest.is_file(), (f, link)
        if u.fragment and dest.suffix == ".html": assert unquote(u.fragment) in pages[dest].ids, (f, link)
        checked += 1
print(f"18 indexable routes, 19 HTML files, sitemap/hreflang/canonical and {checked} local links verified")
