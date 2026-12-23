# OpenDeck-Plugins

Sammlung von Plugins für [OpenDeck](https://github.com/nekename/OpenDeck), als Monorepo.

**Website mit Downloads und Installationsanleitung:** <https://captaincooklp.github.io/opendeck/>

| Ordner | Plugin |
|---|---|
| [`virtualopendeck/`](virtualopendeck/) | VirtualOpenDeck: virtuelle Geräte im Browser |
| [`steamvolume/`](steamvolume/) | SteamVolume: Drehregler steuert die Lautstärke des laufenden Steam-Spiels |
| [`blbattery/`](blbattery/) | BLBattery: Akkustand verbundener Bluetooth-Geräte auf einem Button |
| [`infoscreen/`](infoscreen/) | InfoScreen: Drehregler blättert durch CPU, RAM, GPU, Uhrzeit und Stromverbrauch (Home Assistant) |
| [`essentials/`](essentials/) | Essentials: Media Player, Lautstärke, Öffnen, Mikrofon und Screenshot (Windows) |

## Aktuelle Releases

<!-- releases:start -->
| Plugin | Neueste Version | Datum | Download | Versionen |
|---|---|---|---|---|
| [BLBattery](blbattery/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/blbattery-v0.2.0) | 23.12.2026 | [BLBattery-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/blbattery-v0.2.0/BLBattery-v0.2.0.zip) | [alle](https://github.com/CaptainCookLP/opendeck/releases?q=blbattery) |
| [Essentials](essentials/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/essentials-v0.2.0) | 23.12.2026 | [Essentials-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/essentials-v0.2.0/Essentials-v0.2.0.zip) | [alle](https://github.com/CaptainCookLP/opendeck/releases?q=essentials) |
| [InfoScreen](infoscreen/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/infoscreen-v0.2.0) | 23.12.2026 | [InfoScreen-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/infoscreen-v0.2.0/InfoScreen-v0.2.0.zip) | [alle](https://github.com/CaptainCookLP/opendeck/releases?q=infoscreen) |
| [SteamVolume](steamvolume/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/steamvolume-v0.2.0) | 23.12.2026 | [SteamVolume-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/steamvolume-v0.2.0/SteamVolume-v0.2.0.zip) | [alle](https://github.com/CaptainCookLP/opendeck/releases?q=steamvolume) |
| [VirtualOpenDeck](virtualopendeck/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/virtualopendeck-v0.2.0) | 23.12.2026 | [dev.virtualopendeck-0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/virtualopendeck-v0.2.0/dev.virtualopendeck-0.2.0.zip) | [alle](https://github.com/CaptainCookLP/opendeck/releases?q=virtualopendeck) |
<!-- releases:end -->

Die Tabelle und die Downloads auf der Website werden nach jedem Release automatisch aktualisiert, bitte nicht von Hand ändern.

## Plugins im Überblick

Alle Plugins teilen sich ein Design: dunkler Hintergrund, blaue Liniensymbole, Ampelfarben für Auslastung und Akku und gleich aufgebaute Einstellungen. Die Bilder sind Vorschauen, Schrift und Abstände können auf dem Gerät leicht abweichen. Ein Klick auf ein Bild öffnet die ausführliche Doku.

### [SteamVolume](steamvolume/README.md)

Ein Drehregler steuert die Lautstärke des Steam-Spiels, das gerade läuft. Das Spiel wird automatisch erkannt.

- **Drehen:** Lautstärke ändern
- **Drücken:** stumm an/aus
- **Läuft auf:** Windows und Linux

[![SteamVolume](steamvolume/docs/vorschau.png)](steamvolume/README.md)

### [BLBattery](blbattery/README.md)

Ein Button zeigt den Akkustand der verbundenen Bluetooth-Geräte, von rot über gelb bis grün.

- **Drücken:** nächstes Gerät, auf Wunsch auch automatisch
- **Läuft auf:** Windows und Linux

[![BLBattery](blbattery/docs/vorschau.png)](blbattery/README.md)

### [InfoScreen](infoscreen/README.md)

Ein Drehregler blättert durch CPU, RAM, GPU, Uhrzeit und den Stromverbrauch aus Home Assistant.

- **Drehen:** Seite wechseln
- **Drücken:** automatischen Wechsel starten oder stoppen
- **Läuft auf:** Windows und Linux

[![InfoScreen](infoscreen/docs/vorschau.png)](infoscreen/README.md)

### [Essentials](essentials/README.md)

Standardfunktionen als fünf Aktionen in einem Plugin.

- **Media Player:** Play/Pause mit Cover und Titel, Vor, Zurück, Stopp
- **Lautstärke:** Lauter, Leiser und Stumm als Tasten oder am Drehregler
- **Öffnen:** Programme, Dateien, Ordner und Webseiten, Programme und Ordner auch schließen
- **Mikrofon:** stumm schalten, mit Statusfarbe
- **Screenshot:** Bildschirm, Fenster oder Bereich
- **Läuft auf:** Windows

[![Essentials](essentials/docs/vorschau.png)](essentials/README.md)

### [VirtualOpenDeck](virtualopendeck/README.md)

Stellt virtuelle Ajazz-Controller (AKP03, AKP05, AKP153) bereit, die du im Browser bedienst. OpenDeck behandelt sie wie echte Geräte.

- **Weboberfläche:** <http://127.0.0.1:8765/>, der Port ist über die Einstellungs-Taste änderbar
- **Läuft auf:** Windows, Linux und macOS, benötigt Node.js ab Version 20

[![VirtualOpenDeck](virtualopendeck/docs/vorschau.png)](virtualopendeck/README.md)

## Branches

- `main-dev`: Entwicklung, PRs gehen hierhin.
- `main`: stabiler Stand, von hier werden Releases gebaut.

## CI & Releases

Jedes Plugin hat eigene Workflows unter `.github/workflows/` (`<plugin>-ci.yml`, `<plugin>-release.yml`). Die CI läuft nur, wenn sich im Ordner des Plugins etwas ändert.

Ein Release startest du unter Actions → *&lt;Plugin&gt; Release* → *Run workflow* (Branch `main`) mit der neuen Version. Der Workflow hebt die Version im Plugin-Ordner an, testet, baut das ZIP nur dieses Plugins, committet, setzt den Tag `<plugin>-vX.Y.Z` und veröffentlicht das GitHub-Release mit ZIP und SHA-256. Alle Plugins laufen gleich ab (gemeinsame Schritte in `.github/scripts/release.sh`) und dürfen gleichzeitig gestartet werden. Schlägt ein Lauf fehl, startest du ihn mit derselben Version noch einmal. Alternativ einen passenden Tag pushen, z. B. `git tag steamvolume-v0.2.0 && git push origin steamvolume-v0.2.0`.

Danach trägt der Workflow *README Releases* (`readme-releases.yml`) die neue Version oben in die Tabelle und auf der Website ein (Branch `main`). Er lässt sich auch von Hand starten. Bei einem neuen Plugin muss der Name seines Release-Workflows dort ergänzt werden.

## Website

Die Seite liegt in `index.html` und `website/` und wird über GitHub Pages aus dem Branch `main` veröffentlicht, Änderungen erscheinen also nach dem Merge nach `main`. Bei einem neuen Plugin muss dort ein Abschnitt mit den Markierungen `release:<plugin>` und `version:<plugin>` ergänzt werden. Zum Ansehen reicht es, die `index.html` im Browser zu öffnen.

## Änderungen aus den alten Plugin-Branches übernehmen

Die Ordner sind per Subtree-Merge aus den Branches `virtualopendeck(-dev)` und `steamvolume(-dev)` entstanden, die History ist erhalten (`git log -- steamvolume/`). Liegen dort noch neue Commits, holt man sie so nach:

```bash
git fetch origin steamvolume-dev
git merge -X subtree=steamvolume/ origin/steamvolume-dev
```
