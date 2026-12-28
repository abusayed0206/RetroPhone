"""Rebuilds catalog/phones.tsv and catalog/images/ from the emulators' own repositories.

Run from the repo root: python tools/update_inventory.py   (needs Pillow; GITHUB_TOKEN is optional)

Each emulator's owner adds phones often, so the list is read from their repos, never typed by hand.
Only the release years in catalog/years.tsv are ours.
"""

import io
import json
import os
import re
import shutil
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

from PIL import Image

DCT3 = "djr-747/nokia-dct3-emulator"
NGFXE = "defteame/ngfxe"
NGFXE_ASSETS = "defteame/ngfxe-assets"
S40 = "lori47/nokia-series40-emulator"
ROOT = Path(__file__).resolve().parent.parent / "catalog"
THUMB_HEIGHT = 240
COLUMNS = ["id", "name", "code", "year", "emulator", "status", "image"]


def get(url):
    request = urllib.request.Request(url, headers={"User-Agent": "retrophone-inventory"})
    token = os.environ.get("GITHUB_TOKEN")
    if token and "api.github.com" in url:
        request.add_header("Authorization", f"Bearer {token}")
    for attempt in range(5):
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                return response.read()
        except urllib.error.HTTPError as error:
            # GitHub's file server sometimes answers 503 or 429 under load.
            if error.code not in (429, 500, 502, 503, 504) or attempt == 4:
                raise
        time.sleep(2 ** attempt)


def head(repo):
    return json.loads(get(f"https://api.github.com/repos/{repo}/commits/HEAD"))["sha"]


def tree(repo, sha):
    data = json.loads(get(f"https://api.github.com/repos/{repo}/git/trees/{sha}?recursive=1"))
    return [entry["path"] for entry in data["tree"]]


def raw(repo, sha, path):
    return get(f"https://raw.githubusercontent.com/{repo}/{sha}/{path}")


def thumbnail(data, name):
    image = Image.open(io.BytesIO(data)).convert("RGBA")
    image.thumbnail((THUMB_HEIGHT * 2, THUMB_HEIGHT))
    (ROOT / "images").mkdir(parents=True, exist_ok=True)
    image.save(ROOT / "images" / f"{name}.png", optimize=True)
    return f"images/{name}.png"


def dct3_phones():
    sha = head(DCT3)
    paths = tree(DCT3, sha)
    models = sorted({p.split("/")[2] for p in paths if re.fullmatch(r"src/models/[^/]+/profile\.c", p)})
    shells = {p.split("/")[2] for p in paths if re.fullmatch(r"web/shells/[^/]+/body\.png", p)}
    phones = []
    for model in models:
        text = raw(DCT3, sha, f"src/models/{model}/profile.c").decode("utf-8", "replace")
        found = re.search(r'\.description\s*=\s*"Nokia (\S+) \(([A-Z]{3}-\w+)', text)
        if not found:
            continue
        name, code = found.groups()
        # The 3390 has no shell of its own; it uses the 3310's front.
        shell = model if model in shells else "3310" if "3310" in shells else None
        image = shell and thumbnail(raw(DCT3, sha, f"web/shells/{shell}/body.png"), f"dct3-{model}")
        # The README says every profile boots and registers on the network.
        phones.append([f"dct3-{model}", f"Nokia {name}", code, "", "dct3", "runs", image or ""])
    return sha, phones


def ngfxe_phones():
    sha = head(NGFXE)
    assets_sha = head(NGFXE_ASSETS)
    skins = [p for p in tree(NGFXE_ASSETS, assets_sha) if re.fullmatch(r"skins/[^/]+/[^/]+-front\.webp", p)]
    page = raw(NGFXE, sha, "docs/reference/phones.md").decode("utf-8")
    phones = []
    for line in page.splitlines():
        found = re.fullmatch(r"- \[Nokia ([^\]]+?) \(([A-Z]{2,3}-\w+)\)\]\([^)]*\)(.*)", line.strip())
        if not found:
            continue
        name, code, rest = found.groups()
        status = "in progress" if "brought up" in rest else "runs"
        fronts = sorted(
            (p for p in skins if p.split("/")[1] == code.lower()),
            key=lambda p: ("keypad-lit" in p or "museum" in p or "worn" in p or "shell" in p, p),
        )
        image = fronts and thumbnail(raw(NGFXE_ASSETS, assets_sha, fronts[0]), f"ngfxe-{code.lower()}")
        model = name.split()[0].lower()
        phones.append([f"ngfxe-{model}", f"Nokia {name}", code, "", "ngfxe", status, image or ""])
    return sha, phones


def series40_phones():
    sha = head(S40)
    readme = raw(S40, sha, "README.md").decode("utf-8")
    phones = []
    for line in readme.splitlines():
        found = re.match(r"\|\s*Nokia (\S+) \((RM-\d+)\)\s*\|[^|]*\|([^|]*)\|", line)
        if not found:
            continue
        name, code, status = found.groups()
        status = "runs" if "Boots" in status else "research"
        phones.append([f"s40-{name.lower()}", f"Nokia {name}", code, "", "series40", status, ""])
    return sha, phones


EMULATOR_LINKS = {
    "dct3": "[DCT3 emulator](https://github.com/djr-747/nokia-dct3-emulator)",
    "ngfxe": "[ngfxe](https://github.com/defteame/ngfxe)",
    "series40": "[Series 40 emulator](https://github.com/lori47/nokia-series40-emulator)",
}


def readme_section(rows):
    """The README's working-phone table, from the inventory rows."""
    working = [r for r in rows if r[5] == "runs"]
    other = [r for r in rows if r[5] != "runs"]
    lines = [f"{len(working)} phones work in {len({r[4] for r in working})} emulators:", "",
             "| Phone | Year | Type | Emulator |", "| --- | --- | --- | --- |"]
    lines += [f"| {r[1]} | {r[3] or '?'} | {r[2]} | {EMULATOR_LINKS[r[4]]} |" for r in working]
    if other:
        names = ", ".join(f"{r[1]} ({r[5]}, {EMULATOR_LINKS[r[4]]})" for r in other)
        lines += ["", f"Not working yet: {names}."]
    return "\n".join(lines)


def write_readme(rows):
    path = ROOT.parent / "README.md"
    text = path.read_text(encoding="utf-8")
    start, end = "<!-- inventory:start -->", "<!-- inventory:end -->"
    head, rest = text.split(start, 1)
    body, tail = rest.split(end, 1)
    note = "<!-- Written by tools/update_inventory.py from catalog/phones.tsv; edits here are overwritten. -->"
    path.write_text(f"{head}{start}\n{note}\n{readme_section(rows)}\n{end}{tail}", encoding="utf-8", newline="\n")


def main():
    years = {}
    years_file = ROOT / "years.tsv"
    for line in years_file.read_text(encoding="utf-8").splitlines()[1:]:
        code, year = line.split("\t")[:2]
        years[code] = year
    shutil.rmtree(ROOT / "images", ignore_errors=True)
    revisions = []
    rows = []
    for emulator, collect in [("dct3", dct3_phones), ("ngfxe", ngfxe_phones), ("series40", series40_phones)]:
        sha, phones = collect()
        if not phones:
            sys.exit(f"{emulator}: no phones found; the upstream layout changed")
        revisions.append(f"# {emulator} {sha}")
        rows += phones
    for row in rows:
        row[3] = years.get(row[2], "")
    rows.sort(key=lambda r: (r[3] or "9999", r[1]))
    missing = sorted({r[2] for r in rows if not r[3]})
    lines = revisions + ["\t".join(COLUMNS)] + ["\t".join(r) for r in rows]
    (ROOT / "phones.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    write_readme(rows)
    print(f"{len(rows)} phones; no year for: {', '.join(missing) or 'none'}")


if __name__ == "__main__":
    main()
