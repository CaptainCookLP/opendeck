# OpenDeck-Plugins

Fünf Plugins für [OpenDeck](https://github.com/nekename/OpenDeck), die freie Software für Stream Controller: Spiellautstärke am Drehregler, Akkustand auf der Taste, Systemwerte auf dem Display und mehr. Jedes Plugin lässt sich einzeln installieren.

| Plugin | Was es macht | Läuft auf | Außerdem nötig |
|---|---|---|---|
| [SteamVolume](#steamvolume) | Lautstärke des laufenden Steam-Spiels am Drehregler | Windows, Linux | Linux: `pactl` |
| [BLBattery](#blbattery) | Akkustand verbundener Bluetooth-Geräte auf einer Taste | Windows, Linux | nichts |
| [InfoScreen](#infoscreen) | CPU, RAM, GPU, Uhrzeit und Stromverbrauch am Drehregler | Windows, Linux | Home Assistant, nur für den Stromverbrauch |
| [Essentials](#essentials) | Media Player, Lautstärke, Öffnen, Mikrofon und Screenshot | Windows | nichts |
| [VirtualOpenDeck](#virtualopendeck) | Virtuelle Ajazz-Controller im Browser, ganz ohne Hardware | Windows, Linux, macOS | Node.js ab Version 20 |

**Stand:** Alpha. Essentials ist unter Windows mit OpenDeck getestet. SteamVolume, BLBattery und InfoScreen wurden bisher nur mit einem nachgebauten OpenDeck geprüft, noch nicht mit echten Geräten.

## Installation

Du brauchst [OpenDeck](https://github.com/nekename/OpenDeck/releases/latest) ab Version 2.14.

1. ZIP-Datei des Plugins aus der Tabelle [Aktuelle Releases](#aktuelle-releases) herunterladen. Entpacken ist nicht nötig.
2. In OpenDeck auf **Plugins** → **Aus Datei installieren** klicken und die ZIP-Datei auswählen.
3. Die Aktion des Plugins auf eine Taste oder einen Drehregler ziehen und anklicken, um sie einzustellen.

Bei VirtualOpenDeck fügst du statt Schritt 3 zuerst unter <http://127.0.0.1:8765/> ein Gerät hinzu.

Die ausführliche Anleitung mit Einrichtung, Aktualisieren und Hilfe bei Problemen steht auf der [Website](https://captaincooklp.github.io/opendeck/de/).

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

Die Tabelle wird nach jedem Release automatisch aktualisiert, bitte nicht von Hand ändern.

## Die Plugins

Ein Klick auf ein Bild öffnet die ausführliche Doku. Die Bilder sind Vorschauen, auf dem Gerät können Schrift und Abstände leicht abweichen.

### SteamVolume

Ein Drehregler steuert die Lautstärke des Steam-Spiels, das gerade läuft. Das Spiel wird automatisch erkannt.

- **Drehen:** Lautstärke ändern
- **Drücken:** stumm an/aus

[![SteamVolume: Display-Zustände und Einstellungen](steamvolume/docs/vorschau.png)](steamvolume/README.md)

### BLBattery

Eine Taste zeigt den Akkustand der verbundenen Bluetooth-Geräte, von Rot über Gelb bis Grün.

- **Drücken:** nächstes Gerät, auf Wunsch auch automatisch

[![BLBattery: Tasten-Zustände und Einstellungen](blbattery/docs/vorschau.png)](blbattery/README.md)

### InfoScreen

Ein Drehregler blättert durch CPU, RAM, GPU, Uhrzeit und den Stromverbrauch einer Steckdose aus Home Assistant.

- **Drehen:** Seite wechseln
- **Drücken:** automatischen Wechsel starten oder stoppen

[![InfoScreen: Display-Seiten und Einstellungen](infoscreen/docs/vorschau.png)](infoscreen/README.md)

### Essentials

Fünf Standardfunktionen für Windows (ab Windows 10, Version 1809) in einem Plugin.

- **Media Player:** Play/Pause mit Cover und Titel, Vor, Zurück, Stopp
- **Lautstärke:** Lauter, Leiser und Stumm als Tasten oder am Drehregler
- **Öffnen:** Programme, Dateien, Ordner und Webseiten, Programme und Ordner auch schließen
- **Mikrofon:** stumm schalten, mit Statusfarbe
- **Screenshot:** Bildschirm, Fenster oder Bereich

[![Essentials: Tasten, Drehregler-Display und Einstellungen](essentials/docs/vorschau.png)](essentials/README.md)

### VirtualOpenDeck

Stellt virtuelle Ajazz-Controller (AKP03, AKP05, AKP153) bereit, die du im Browser bedienst. OpenDeck behandelt sie wie echte Geräte. Den Port der Weboberfläche änderst du über die Einstellungs-Taste.

[![VirtualOpenDeck: Weboberfläche, Einstellungs-Taste und Einstellungen](virtualopendeck/docs/vorschau.png)](virtualopendeck/README.md)

## Entwicklung

VirtualOpenDeck ist in JavaScript (Node.js) geschrieben, die anderen Plugins in Rust. Jedes Plugin liegt in einem eigenen Ordner und wird dort gebaut und getestet:

```bash
# SteamVolume, BLBattery, InfoScreen und Essentials
cd steamvolume
python3 scripts/validate_plugin.py
cargo test                # BLBattery braucht dafür unter Linux dbus-daemon
cargo build --release
```

```bash
# VirtualOpenDeck
cd virtualopendeck
npm ci
npm test
npm run dev               # nur die Weboberfläche, ohne OpenDeck
```

```text
<plugin>/             Quellcode, Doku und Skripte eines Plugins
<plugin>/*.sdPlugin/  Plugin-Ordner für OpenDeck (Manifest, Icons, Einstellungen)
.github/              CI und Releases
index.html, de/, website/  Website
```

### Mitmachen

Fehler und Wünsche gern als [Issue](https://github.com/CaptainCookLP/opendeck/issues) melden, am besten mit Plugin, Version und Betriebssystem.

Entwickelt wird auf `main-dev`, Pull Requests gehen dorthin. `main` ist der stabile Stand, aus dem die Releases gebaut werden. Die CI eines Plugins läuft nur, wenn sich in seinem Ordner oder an seinem CI-Workflow etwas ändert.

### Release veröffentlichen

Unter **Actions** → *&lt;Plugin&gt; Release* → **Run workflow** den Branch `main` wählen und die neue Version eingeben (`X.Y.Z`). Der Workflow setzt die Version, testet, baut das ZIP, setzt den Tag `<plugin>-vX.Y.Z` und veröffentlicht das Release mit SHA-256. Schlägt ein Lauf fehl, startest du ihn mit derselben Version noch einmal. Mehrere Plugins dürfen gleichzeitig laufen.

Alternativ pushst du selbst einen Tag, zum Beispiel `steamvolume-v0.3.0`. Dann muss die Version in den Dateien schon stimmen.

Danach trägt der Workflow *README Releases* (`readme-releases.yml`) die Version in die Tabelle oben und auf der Website ein. Er lässt sich auch von Hand starten.

### Website

Die Seite gibt es auf Englisch (`index.html`, Standard) und Deutsch (`de/index.html`). Änderungen am Text gehören in beide Dateien. Stile, Skript und Bilder liegen in `website/`. GitHub Pages veröffentlicht sie aus `main`, Änderungen erscheinen also erst nach dem Merge. Zum Ansehen reicht es, die `index.html` im Browser zu öffnen.

### Neues Plugin ergänzen

- In `readme-releases.yml` den Namen des neuen Release-Workflows unter `workflows` eintragen. Die Zeile in der Release-Tabelle entsteht dann von selbst.
- In `index.html` und `de/index.html` je einen Abschnitt mit den Markierungen `release:<plugin>` und `version:<plugin>` anlegen.
- In dieser README die Übersicht und den Abschnitt [Die Plugins](#die-plugins) erweitern.

## Lizenz

[MIT](LICENSE). Die Plugins sind mit Unterstützung von KI (Claude) entstanden. Dies ist ein unabhängiges Projekt und gehört nicht zu OpenDeck, Valve, Ajazz oder Elgato.
