# OpenDeck-Plugins

Sammlung von Plugins für [OpenDeck](https://github.com/nekename/OpenDeck), als Monorepo.

| Ordner | Plugin | Releases (Tag-Präfix) |
|---|---|---|
| [`virtualopendeck/`](virtualopendeck/) | VirtualOpenDeck: virtuelle Geräte im Browser | [`virtualopendeck-vX.Y.Z`](https://github.com/CaptainCookLP/opendeck/releases?q=virtualopendeck) |
| [`steamvolume/`](steamvolume/) | SteamVolume: Drehregler steuert die Lautstärke des laufenden Steam-Spiels | [`steamvolume-vX.Y.Z`](https://github.com/CaptainCookLP/opendeck/releases?q=steamvolume) |
| [`blbattery/`](blbattery/) | BLBattery: Akkustand verbundener Bluetooth-Geräte auf einem Button | [`blbattery-vX.Y.Z`](https://github.com/CaptainCookLP/opendeck/releases?q=blbattery) |
| [`infoscreen/`](infoscreen/) | InfoScreen: Drehregler blättert durch CPU, RAM, GPU, Uhrzeit und Stromverbrauch (Home Assistant) | [`infoscreen-vX.Y.Z`](https://github.com/CaptainCookLP/opendeck/releases?q=infoscreen) |

## Branches

- `main-dev`: Entwicklung, PRs gehen hierhin.
- `main`: stabiler Stand, von hier werden Releases gebaut.

## CI & Releases

Jedes Plugin hat eigene Workflows unter `.github/workflows/` (`<plugin>-ci.yml`, `<plugin>-release.yml`). Die CI läuft nur, wenn sich im Ordner des Plugins etwas ändert.

Ein Release startest du unter Actions → *&lt;Plugin&gt; Release* → *Run workflow* (Branch `main`) mit der neuen Version. Der Workflow hebt die Version im Plugin-Ordner an, committet, setzt den Tag `<plugin>-vX.Y.Z` und veröffentlicht das GitHub-Release mit dem ZIP nur dieses Plugins. Alternativ einen passenden Tag pushen, z. B. `git tag steamvolume-v0.2.0 && git push origin steamvolume-v0.2.0`.

## Änderungen aus den alten Plugin-Branches übernehmen

Die Ordner sind per Subtree-Merge aus den Branches `virtualopendeck(-dev)` und `steamvolume(-dev)` entstanden, die History ist erhalten (`git log -- steamvolume/`). Liegen dort noch neue Commits, holt man sie so nach:

```bash
git fetch origin steamvolume-dev
git merge -X subtree=steamvolume/ origin/steamvolume-dev
```
