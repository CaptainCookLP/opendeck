#!/usr/bin/env python3
"""Schreibt die Tabelle "Aktuelle Releases" in der README im Wurzelordner neu und trägt
Versionen und Downloads auf der Website (index.html und de/index.html) ein.

Aufruf: readme_releases.py RELEASES.json
RELEASES.json ist die Ausgabe von: gh api --paginate --slurp "repos/OWNER/REPO/releases?per_page=100"

Welche Plugins es gibt, steht in .github/workflows/*-release.yml (PLUGIN und NAME unter env).
Neue Plugins erscheinen in der README dadurch von selbst. Auf der Website brauchen sie einen eigenen
Abschnitt je Sprache mit den Markierungen <!-- release:PLUGIN --><!-- /release --> und <!-- version:PLUGIN --><!-- /version -->.
"""
import html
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


def details(entry):
    """Versionsnummer, Datum und ZIP eines Eintrags aus latest()."""
    stable, version, release = entry
    year, month, day = release["published_at"][:10].split("-")
    archive = next((a for a in release["assets"] if a["name"].endswith(".zip")), None)
    label = "v" + ".".join(map(str, version))
    return label, "" if stable else " (Vorabversion)", f"{day}.{month}.{year}", archive


def row(releases, plugin, name):
    all_versions = f"[alle]({REPO_URL}/releases?q={plugin})"
    entry = latest(releases, plugin)
    if entry is None:
        return f"| [{name}]({plugin}/) | noch kein Release | | | |"
    version, suffix, date, archive = details(entry)
    label = f"[{version}]({entry[2]['html_url']}){suffix}"
    download = f"[{archive['name']}]({archive['browser_download_url']})" if archive else ""
    return f"| [{name}]({plugin}/) | {label} | {date} | {download} | {all_versions} |"


# Texte der Website je Sprache. Die READMEs der Plugins gibt es nur auf Deutsch.
SITE = {
    "index.html": {
        "docs": "Full docs (German)", "none": "The download will follow with the first release.", "soon": "Coming soon",
        "download": "Download {name}", "released": "{version}{suffix}, {date}", "prerelease": " (pre-release)",
    },
    "de/index.html": {
        "docs": "Alle Details", "none": "Der Download folgt mit dem ersten Release.", "soon": "Folgt",
        "download": "{name} herunterladen", "released": "{version}{suffix} vom {date}", "prerelease": " (Vorabversion)",
    },
}


def website(page, text, releases, plugin, name):
    """Füllt die Markierungen eines Plugins auf einer Seite der Website."""
    words = SITE[page]
    docs = f'<a href="{REPO_URL}/blob/main/{plugin}/README.md">{words["docs"]}</a>'
    entry = latest(releases, plugin)
    if entry is None:
        button, link = f"<span>{words['none']}</span>", words["soon"]
    else:
        version, suffix, date, archive = details(entry)
        if suffix:
            suffix = words["prerelease"]
        if page == "index.html":
            date = "-".join(reversed(date.split(".")))
        url = html.escape(archive["browser_download_url"] if archive else entry[2]["html_url"])
        button = f'<a class="btn" href="{url}">{words["download"].format(name=name)}</a>'
        button += f'<span>{words["released"].format(version=version, suffix=suffix, date=date)}</span>'
        link = f'<a href="{url}">{version}</a>{suffix}'
    for kind, content in (("release", f'<div class="get">{button}{docs}</div>'), ("version", link)):
        pattern = rf"(<!-- {kind}:{re.escape(plugin)} -->).*?(<!-- /{kind} -->)"
        text, count = re.subn(pattern, lambda m: m[1] + content + m[2], text, flags=re.S)
        if count != 1:
            print(f"::warning::{page}: Markierung {kind}:{plugin} kommt {count}-mal vor statt einmal")
    return text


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

    for page in SITE:
        site = ROOT / page
        text = site.read_text(encoding="utf-8")
        for plugin, name in plugins():
            text = website(page, text, releases, plugin, name)
        site.write_text(text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
