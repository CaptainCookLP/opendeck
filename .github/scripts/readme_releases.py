#!/usr/bin/env python3
"""Schreibt die Tabelle "Aktuelle Releases" in der README im Wurzelordner neu.

Aufruf: readme_releases.py RELEASES.json
RELEASES.json ist die Ausgabe von: gh api --paginate --slurp "repos/OWNER/REPO/releases?per_page=100"

Welche Plugins es gibt, steht in .github/workflows/*-release.yml (PLUGIN und NAME unter env).
Neue Plugins erscheinen dadurch von selbst.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REPO_URL = "https://github.com/CaptainCookLP/opendeck"
START, END = "<!-- releases:start -->", "<!-- releases:end -->"


def plugins():
    for path in sorted((ROOT / ".github/workflows").glob("*-release.yml")):
        env = dict(re.findall(r"^  (PLUGIN|NAME): *(\S+) *$", path.read_text(encoding="utf-8"), re.M))
        if len(env) != 2:
            sys.exit(f"{path.name}: PLUGIN oder NAME fehlt unter env")
        yield env["PLUGIN"], env["NAME"]


def latest(releases, plugin):
    """Höchste stabile Version, eine Vorabversion nur, wenn es keine stabile gibt."""
    found = []
    for release in releases:
        match = re.fullmatch(re.escape(plugin) + r"-v(\d+)\.(\d+)\.(\d+)", release["tag_name"])
        if match and not release["draft"]:
            found.append((not release["prerelease"], tuple(map(int, match.groups())), release))
    return max(found, key=lambda entry: entry[:2], default=None)


def row(releases, plugin, name):
    all_versions = f"[alle]({REPO_URL}/releases?q={plugin})"
    entry = latest(releases, plugin)
    if entry is None:
        return f"| [{name}]({plugin}/) | noch kein Release | | | |"
    stable, version, release = entry
    label = f"[v{'.'.join(map(str, version))}]({release['html_url']})" + ("" if stable else " (Vorabversion)")
    year, month, day = release["published_at"][:10].split("-")
    archive = next((a for a in release["assets"] if a["name"].endswith(".zip")), None)
    download = f"[{archive['name']}]({archive['browser_download_url']})" if archive else ""
    return f"| [{name}]({plugin}/) | {label} | {day}.{month}.{year} | {download} | {all_versions} |"


def main():
    pages = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    releases = [release for page in pages for release in page]
    table = [
        "| Plugin | Neueste Version | Datum | Download | Versionen |",
        "|---|---|---|---|---|",
        *(row(releases, plugin, name) for plugin, name in plugins()),
    ]
    readme = ROOT / "README.md"
    text = readme.read_text(encoding="utf-8")
    if text.count(START) != 1 or text.count(END) != 1 or text.index(START) > text.index(END):
        sys.exit(f"README.md: Die Markierungen {START} und {END} müssen je einmal vorkommen")
    before, rest = text.split(START)
    after = rest.split(END)[1]
    readme.write_text(before + "\n".join([START, *table, END]) + after, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
