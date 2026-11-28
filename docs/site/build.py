"""Render Vietnamese HTML articles into the static GitHub Pages artifact."""

from argparse import ArgumentParser
from collections import Counter
from html import escape
from html.parser import HTMLParser
import json
from pathlib import Path
import re
from shutil import copytree
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parent.parent
SOURCE = "https://github.com/triet4p/projecta/blob/v1.0.0/"

NAV = {
    "Sử dụng": {
        "Bắt đầu": ("use", "use-workflows", "use-limits"),
        "Ghi và duyệt": ("compose", "review", "assisted-authoring"),
        "Tra cứu và quản lý": ("lookup", "connections", "transfer"),
    },
    "Kỹ thuật": {
        "Phát triển": ("build", "build-change", "change-retrieval", "change-connector"),
        "Kiến trúc": ("architecture", "capture-flow", "retrieval-flow", "connector-flow", "portable-flow"),
        "Mẫu thiết kế": ("patterns", "text-anchor", "review-receipts", "inference-revisions"),
        "Vận hành": ("operations",),
    },
    "Tham chiếu": {"Hợp đồng": ("reference", "ontology")},
}
LABELS = {
    "use": "Duyệt ghi chú đầu tiên", "use-workflows": "Phạm vi và cách làm việc",
    "use-limits": "Cài đặt và sự cố", "compose": "Soạn biên bản", "review": "Duyệt ứng viên",
    "assisted-authoring": "Dùng gợi ý AI", "lookup": "Graph và hỏi đáp", "connections": "Nhập GitHub Issues",
    "transfer": "Chuyển hoặc xóa dự án", "build": "Dựng môi trường phát triển",
    "build-change": "Sửa hành vi chọn đoạn", "change-retrieval": "Thêm cách hỏi Q&A",
    "change-connector": "Đổi lookback của connector", "architecture": "Ranh giới các tầng",
    "capture-flow": "Luồng ghi và duyệt", "retrieval-flow": "Luồng hỏi đáp",
    "connector-flow": "Luồng đồng bộ", "portable-flow": "Luồng nhập và xóa",
    "patterns": "Chọn mẫu theo vấn đề", "text-anchor": "TextAnchor",
    "review-receipts": "Biên nhận bất biến", "inference-revisions": "Revision của suy luận",
    "operations": "Chẩn đoán và sao lưu", "reference": "API, cấu hình và lỗi", "ontology": "RDF và SHACL",
}
STARTS = ("use", "build", "reference")
LOCALS = ("assets", "diagrams")


class Article(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.route = path.stem
        self.body = path.read_text(encoding="utf-8")
        self.ids = Counter()
        self.links = []
        self.headings = []
        self.chunks = []
        self.heading = None
        self.feed(self.body)
        self.close()
        titles = [label for tag, _, label in self.headings if tag == "h1"]
        if len(titles) != 1 or any(n != 1 for n in self.ids.values()):
            raise ValueError(f"{path.name}: expected one H1 and unique ids")
        self.title = titles[0]

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        anchor = attrs.get("id")
        if anchor:
            self.ids[anchor] += 1
        for attr in ("href", "src"):
            if attrs.get(attr):
                self.links.append(attrs[attr])
        if tag in ("h1", "h2"):
            if tag == "h2" and not anchor:
                raise ValueError(f"{self.route}: every H2 needs a stable id")
            self.heading = (tag, anchor, [])
            if tag == "h2":
                self.chunks.append((anchor, []))

    def handle_endtag(self, tag):
        if self.heading and tag == self.heading[0]:
            level, anchor, text = self.heading
            self.headings.append((level, anchor, "".join(text).strip()))
            self.heading = None

    def handle_data(self, data):
        if self.heading:
            self.heading[2].append(data)
        if not self.chunks:
            self.chunks.append((None, []))
        self.chunks[-1][1].append(data)


def link(route, label, current=None):
    active = ' aria-current="page"' if route == current else ""
    return f'<a href="{route}.html"{active}>{escape(label)}</a>'


def render(article, section, groups):
    route = article.route
    current = next((start for start, name in zip(STARTS, NAV) if name == section), None)
    paths = "".join(
        link(start, name, route) if start == route else
        f'<a href="{start}.html" class="path-active">{escape(name)}</a>' if start == current else
        link(start, name)
        for start, name in zip(STARTS, NAV)
    )
    if not groups:
        groups = {"Lộ trình": STARTS}
    sidebar = "".join(
        f'<section><h2>{escape(name)}</h2><ul>'
        + "".join(f'<li>{link(page, LABELS[page], route)}</li>' for page in pages)
        + '</ul></section>' for name, pages in groups.items()
    )
    group = next((name for name, pages in groups.items() if route in pages), "")
    crumb = (f'<p class="crumb">{link(current, section)} <span aria-hidden="true">/</span> {escape(group)}</p>'
             if current and current != route else "")
    toc_links = [f'<li><a href="#{escape(anchor)}">{escape(label)}</a></li>'
                 for tag, anchor, label in article.headings if tag == "h2"]
    toc = (f'<aside class="toc" aria-label="Trong bài này"><p>Trong bài này</p><ol>{"".join(toc_links)}</ol></aside>'
           if len(toc_links) > 1 and route not in ("index", "search") else "")
    mobile_toc = (f'<details class="mobile-toc"><summary>Trong bài này</summary><ol>{"".join(toc_links)}</ol></details>'
                  if toc else "")
    body = article.body.replace('href="repo:', f'href="{SOURCE}')
    if mobile_toc:
        heading_start = body.index("<h2 ")
        body = body[:heading_start] + mobile_toc + body[heading_start:]
    return f'''<!doctype html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(article.title)} · Projecta</title>
<link rel="icon" href="favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="assets/reading.css">
{('<script src="assets/toc.js" defer></script>' if toc else '')}
</head>
<body>
<a class="skip" href="#main">Chuyển đến nội dung</a>
<header><div class="bar">
<a class="brand" href="index.html">Projecta <span>Tài liệu</span></a>
<nav aria-label="Lộ trình đọc">{paths}</nav>
<a class="search" href="search.html">Tìm <span>tài liệu</span></a>
</div></header>
<div class="layout{' home' if route in ('index', 'search') else ''}">
<details class="mobile-nav"><summary>Danh mục</summary><nav aria-label="Danh mục trên màn hình nhỏ">{sidebar}</nav></details>
<nav class="sidebar" aria-label="Danh mục">{sidebar}</nav>
<main id="main">{crumb}
{body}
<footer><a href="https://github.com/triet4p/projecta/issues">Góp ý tài liệu</a><span>Projecta 1.0.0</span></footer>
</main>
{toc}
</div>
</body>
</html>
'''


def validate(index):
    fails = []
    for route, article in index.items():
        for target in article.links:
            url = urlsplit(target)
            if url.scheme == "repo":
                if not (REPO / unquote(url.path)).exists():
                    fails.append(f"{route}: source not found: {target}")
                continue
            if url.scheme or url.netloc:
                continue
            if not url.path or url.path.endswith(".html"):
                page = route if not url.path else url.path.removesuffix(".html")
                if page not in index or (url.fragment and unquote(url.fragment) not in index[page].ids):
                    fails.append(f"{route}: page or anchor not found: {target}")
            elif url.path != "assets/search-data.js" and not (ROOT / unquote(url.path)).is_file():
                fails.append(f"{route}: file not found: {target}")
    if fails:
        raise ValueError("\n".join(fails))


def build(output):
    sections = {route: (section, groups) for section, groups in NAV.items()
                for pages in groups.values() for route in pages}
    if LABELS.keys() != sections.keys():
        raise ValueError("Every navigation route needs one short label")
    index = {path.stem: Article(path) for path in sorted((ROOT / "articles").glob("*.html"))}
    if index.keys() != sections.keys() | {"index", "search"}:
        raise ValueError(f"Articles and navigation differ: {index.keys() ^ (sections.keys() | {'index', 'search'})}")
    validate(index)
    if output == ROOT or ROOT in output.parents or output in ROOT.parents:
        raise ValueError("Use a separate output directory, e.g. build/docs-site")
    output.mkdir(parents=True, exist_ok=True)
    for directory in LOCALS:
        copytree(ROOT / directory, output / directory, dirs_exist_ok=True)
    for name in ("favicon.svg", ".nojekyll"):
        (output / name).write_bytes((ROOT / name).read_bytes())
    entries = []
    for route, article in index.items():
        section, groups = sections.get(route, (None, None))
        (output / f"{route}.html").write_text(render(article, section, groups), encoding="utf-8")
        if route != "search":
            labels = {anchor: title for _, anchor, title in article.headings}
            for anchor, text in article.chunks:
                url = f"{route}.html" + (f"#{anchor}" if anchor else "")
                body = re.sub(r"\s+", " ", " ".join(text)).strip()
                entries.append([url, article.title, labels.get(anchor, ""), body])
    (output / "assets" / "search-data.js").write_text(
        "const DOCS = " + json.dumps(entries, ensure_ascii=False) + ";\n", encoding="utf-8"
    )
    print(f"Built {len(index)} pages; validated article links and anchors; indexed {len(entries)} sections.")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    build(parser.parse_args().output.resolve())
