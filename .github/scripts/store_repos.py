#!/usr/bin/env python3
"""Kopiert das neueste stabile Release jedes Plugins in sein eigenes Repo opendeck-<name>.

Der Plugin-Store von OpenDeck erwartet ein Repo je Plugin: Er installiert immer das neueste Release
des Repos und vergleicht dessen Tag (vX.Y.Z) mit der installierten Version. Aus dem Monorepo mit Tags
wie essentials-vX.Y.Z geht beides nicht.

Aufruf: store_repos.py RELEASES.json [PLUGIN]
RELEASES.json wie bei readme_releases.py, PLUGIN ist der Ordnername (ohne Angabe: alle).
Umgebung: GH_TOKEN mit Schreibrecht (Contents) auf die Store-Repos, Git muss es nutzen (gh auth setup-git).

Schon veröffentlichte Versionen und noch nicht angelegte Repos werden übersprungen, der Aufruf lässt
sich also jederzeit wiederholen.
"""
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from readme_releases import REPO_URL, ROOT, latest, plugins

OWNER, MONOREPO = REPO_URL.split("/")[-2:]
NOTICE = f"""
---

This repository is generated from the [{MONOREPO}]({REPO_URL}) monorepo with every release.
Please open issues and pull requests [there]({REPO_URL}/issues).
"""


def run(*args, cwd=ROOT, **options):
    return subprocess.run(args, cwd=cwd, check=True, text=True, stdout=subprocess.PIPE, **options).stdout.strip()


def api(path):
    """Antwort der GitHub-API oder None bei 404."""
    result = subprocess.run(["gh", "api", path], text=True, capture_output=True)
    if result.returncode == 0:
        return json.loads(result.stdout)
    if "HTTP 404" in result.stderr:
        return None
    raise RuntimeError(f"{path}: {result.stderr.strip()}")


def catalogue_entry(plugin):
    text = (ROOT / plugin / "docs/openaction-catalogue-entry.json").read_text(encoding="utf-8")
    return next(iter(json.loads("{" + text + "}").values()))


def check_settings(plugin, info):
    """Warnt, wenn das Repo so nicht durch die Prüfung des Stores käme."""
    expected = catalogue_entry(plugin)["description"]
    if info["private"]:
        print(f"::warning::{info['full_name']} ist privat, der Store braucht ein öffentliches Repo")
    if "openaction" not in info["topics"]:
        print(f"::warning::{info['full_name']}: Topic openaction fehlt")
    if info["description"] != expected:
        print(f"::warning::{info['full_name']}: Beschreibung muss lauten: {expected}")


def export(plugin, tag, target):
    """Ersetzt den Inhalt von target durch den Plugin-Ordner aus dem Tag."""
    for path in target.iterdir():
        if path.name != ".git":
            shutil.rmtree(path) if path.is_dir() else path.unlink()
    with tempfile.TemporaryDirectory() as temp:
        archive = Path(temp, "source.tar")
        run("git", "archive", "--format=tar", "-o", str(archive), f"{tag}:{plugin}")
        run("tar", "-xf", str(archive), "-C", str(target))
    if not (target / "LICENSE").exists():
        shutil.copy(ROOT / "LICENSE", target)
    readme = target / "README.md"
    # Verweise auf andere Ordner des Monorepos gehen hier sonst ins Leere
    text = readme.read_text(encoding="utf-8").replace("](../", f"]({REPO_URL}/blob/main/")
    readme.write_text(text.rstrip() + "\n" + NOTICE, encoding="utf-8")


def publish(plugin, name, releases):
    repo = f"{OWNER}/opendeck-{name.lower()}"
    entry = latest(releases, plugin)
    if entry is None or not entry[0]:
        print(f"{name}: noch kein stabiles Release")
        return
    info = api(f"repos/{repo}")
    if info is None:
        print(f"::warning::{repo} gibt es nicht, oder STORE_REPOS_TOKEN hat keinen Zugriff darauf")
        return
    check_settings(plugin, info)

    source = entry[2]["tag_name"]
    version = ".".join(map(str, entry[1]))
    tag = f"v{version}"
    if api(f"repos/{repo}/releases/tags/{tag}"):
        print(f"{name}: {tag} ist schon in {repo}")
        return

    with tempfile.TemporaryDirectory() as temp:
        target, assets = Path(temp, "repo"), Path(temp, "assets")
        run("gh", "release", "download", source, "--repo", f"{OWNER}/{MONOREPO}", "--dir", str(assets))
        files = sorted(map(str, assets.iterdir()))
        # Bei mehreren ZIPs müsste der Nutzer in OpenDeck eines auswählen
        if sum(file.endswith(".zip") for file in files) != 1:
            raise RuntimeError(f"{source}: genau ein ZIP erwartet, gefunden: {files}")

        run("git", "clone", "--quiet", f"https://github.com/{repo}.git", str(target))
        run("git", "checkout", "--quiet", "-B", "main", cwd=target)
        export(plugin, source, target)
        manifest = json.loads(next(target.glob("*.sdPlugin/manifest.json")).read_text(encoding="utf-8"))
        if ".".join(manifest["Version"].split(".")[:3]) != version:
            raise RuntimeError(f"{source}: im Manifest steht Version {manifest['Version']}")
        run("git", "add", "--all", cwd=target)
        if run("git", "status", "--porcelain", cwd=target):
            run("git", "commit", "--quiet", "-m", f"{name} {tag}", cwd=target)
        run("git", "tag", "--force", tag, cwd=target)
        run("git", "push", "--quiet", "--atomic", "origin", "HEAD:refs/heads/main", f"+refs/tags/{tag}", cwd=target)
        run("gh", "release", "create", tag, *files, "--repo", repo, "--verify-tag", "--title", f"{name} {tag}",
            "--notes", f"Release notes: {entry[2]['html_url']}")
    print(f"{name}: {tag} in {repo} veröffentlicht")


def main():
    pages = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    releases = [release for page in pages for release in page]
    only = sys.argv[2] if len(sys.argv) > 2 else ""
    selected = [(plugin, name) for plugin, name in plugins() if only in ("", plugin)]
    if not selected:
        sys.exit(f"Plugin {only} gibt es nicht")
    failed = False
    for plugin, name in selected:
        try:
            publish(plugin, name, releases)
        except (RuntimeError, subprocess.CalledProcessError) as error:
            print(f"::error::{name}: {error}")
            failed = True
    sys.exit(failed)


if __name__ == "__main__":
    main()
