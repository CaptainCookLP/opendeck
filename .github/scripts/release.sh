#!/usr/bin/env bash
# Gemeinsame Release-Schritte aller Plugins (siehe .github/workflows/*-release.yml).
#
#   release.sh version            Version aus Eingabe oder Tag lesen, prüfen, nach $GITHUB_OUTPUT schreiben
#   release.sh commit             Versions-Commit und Tag pushen (nur manueller Start)
#   release.sh publish DATEI...   GitHub-Release mit diesen Dateien veröffentlichen
#
# Umgebung: PLUGIN (Ordner und Tag-Präfix), NAME (Anzeigename), GH_TOKEN, dazu
#   INPUT_VERSION (version, nur manueller Start), VERSION (commit, publish), PRERELEASE (publish)
set -euo pipefail

TRIES=8
pause() { sleep "${RELEASE_PAUSE:-$((RANDOM % 5 + $1 * 2))}"; }
fail() { echo "::error::$*"; exit 1; }

# Gibt published, draft oder none aus. GitHub antwortet gelegentlich mit HTTP 500, daher mit Wiederholung.
release_state() {
  local out i
  for ((i = 1; i <= TRIES; i++)); do
    if out=$(gh release view "$1" --json isDraft --jq .isDraft 2>&1); then
      if [ "$out" = true ]; then echo draft; else echo published; fi
      return
    fi
    case "$out" in *"release not found"*) echo none; return ;; esac
    echo "Abfrage von $1 fehlgeschlagen (Versuch $i): $out" >&2
    pause "$i"
  done
  return 1
}

cmd_version() {
  local v=${INPUT_VERSION:-$GITHUB_REF_NAME} state
  v=${v#"$PLUGIN"-}; v=${v#v}
  [[ $v =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "Ungültige Version: $v (erwartet X.Y.Z)"
  state=$(release_state "$PLUGIN-v$v") || fail "GitHub ist nicht erreichbar, bitte später erneut starten"
  [ "$state" = none ] || fail "Release $PLUGIN-v$v gibt es schon ($state)"
  echo "version=$v" >> "$GITHUB_OUTPUT"
}

# Andere Releases dürfen gleichzeitig auf denselben Branch pushen: Der Versions-Commit wird auf
# den neuesten Stand gesetzt und der Push bei Bedarf wiederholt.
cmd_commit() {
  local tag=$PLUGIN-v$VERSION branch=$GITHUB_REF_NAME built i
  cd "$(git rev-parse --show-toplevel)"
  git config user.name "github-actions[bot]"
  git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
  # Die Version kann schon stimmen (z. B. erstes Release), dann ohne Versions-Commit
  git diff --quiet || git commit -qam "$NAME: Release v$VERSION"
  built=$(git rev-parse "HEAD:$PLUGIN")
  for ((i = 1; i <= TRIES; i++)); do
    if git fetch -q origin "$branch"; then
      git rebase -q FETCH_HEAD || { git rebase --abort; fail "$PLUGIN/ wurde auf $branch inzwischen geändert, bitte Release neu starten"; }
      # Der Tag muss genau den Stand enthalten, aus dem gebaut wurde
      [ "$(git rev-parse "HEAD:$PLUGIN")" = "$built" ] || fail "$PLUGIN/ wurde auf $branch inzwischen geändert, bitte Release neu starten"
      # Ein Tag ohne Release stammt aus einem abgebrochenen Lauf und wird verschoben
      git tag -f "$tag"
      if git push --atomic origin "HEAD:refs/heads/$branch" "+refs/tags/$tag"; then return; fi
    fi
    echo "Push nicht möglich (Versuch $i), neuer Versuch"
    pause "$i"
  done
  fail "Push nach $TRIES Versuchen nicht möglich"
}

cmd_publish() {
  local tag=$PLUGIN-v$VERSION args prev state i
  args=(--title "$NAME v$VERSION" --generate-notes --verify-tag)
  [ "${PRERELEASE:-}" != true ] || args+=(--prerelease)
  prev=$(git tag -l "$PLUGIN-v*" --sort=-v:refname | grep -vx "$tag" | head -1 || true)
  [ -z "$prev" ] || args+=(--notes-start-tag "$prev")
  for ((i = 1; i <= TRIES; i++)); do
    if gh release create "$tag" "$@" "${args[@]}"; then return; fi
    echo "Veröffentlichen fehlgeschlagen (Versuch $i)"
    pause "$i"
    # Der Aufruf kann trotz Fehlermeldung ganz oder halb durchgelaufen sein
    state=$(release_state "$tag") || continue
    case $state in
      published) return ;;
      draft) gh release delete "$tag" --yes || true ;;
    esac
  done
  fail "Release $tag konnte nicht veröffentlicht werden, bitte den Workflow neu starten"
}

cmd=${1:-}; shift || true
case $cmd in
  version | commit | publish) "cmd_$cmd" "$@" ;;
  *) fail "Aufruf: release.sh version|commit|publish" ;;
esac
