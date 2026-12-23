# SteamVolume

OpenDeck-Plugin: Ein Drehregler steuert die Lautstärke des **aktuell laufenden Steam-Spiels**.
Entwickelt für den STREONOR Stream Controller S10 (Pro), funktioniert mit jedem Gerät, das OpenDeck als Encoder meldet.

![SteamVolume: Display-Zustände und Einstellungen](docs/vorschau.png)

## Funktionen
- **Drehen:** Lautstärke des Spiels ± Schrittweite (1/2/5/10 %).
- **Drücken:** Stumm an/aus (abschaltbar).
- **Display:** Spiel-Icon (aus dem Steam-Bibliothekscache, abschaltbar, sonst ein Gamepad-Symbol), Spielname, Prozent und Balken. Bei „Stumm“ bleibt die eingestellte Lautstärke als grauer Balken sichtbar. Hinweise: „Kein Spiel“, „Kein Ton“.
- **Plattformen:** Windows und Linux in **einem** Plugin-Paket (OpenDeck wählt `steamvolume.exe` bzw. `steamvolume` automatisch).
- **Kategorie:** Die Aktion erscheint in OpenDeck unter **SteamVolume** (nicht mehr unter „Custom“).
- **Spielerkennung:**
  1. `<Steam>/logs/gameprocess_log.txt` (AppID, PID; Kindprozesse werden mitgenommen, unter Linux also auch Proton/Wine-Prozesse)
  2. Fallback: `RunningAppID` aus der Registry (`HKCU\Software\Valve\Steam`, Windows) bzw. `~/.steam/registry.vdf` (Linux) + Prozesse im Installationsordner des Spiels
- **Audio:** Windows über die Audiositzungen (Core Audio), Linux über die Wiedergabeströme von PulseAudio/PipeWire (`pactl`).
- **Steam-Ordner:** Der erkannte Standardordner (Registry/Standardpfade, inkl. weiterer Bibliotheken aus `libraryfolders.vdf`) wird automatisch ins Textfeld eingetragen, ein eigener Pfad ist möglich. „Prüfen“ zeigt darunter das Ergebnis mit grünem oder rotem Punkt.

## Sprachen
Wie OpenDeck selbst: Englisch, Deutsch, Koreanisch, Portugiesisch (Brasilien), Schwedisch, Ukrainisch (Fallback: Englisch). Das Display und der Property Inspector folgen der Sprache, die OpenDeck meldet. Zusätzlich liegen Sprachdateien (`de.json` usw.) für Name und Tooltip im Plugin-Ordner.

## Installation (Windows und Linux)
Benötigt wegen des eigenen Display-Layouts OpenDeck ab 2.14 (Geräte aus Geräte-Plugins, z. B. Ajazz), für das Stream Deck + ab 2.13.

1. `SteamVolume-vX.Y.Z.zip` aus den [Releases](https://github.com/CaptainCookLP/opendeck/releases?q=steamvolume) herunterladen (Tags `steamvolume-vX.Y.Z`) (Test-Builds: Actions → Artefakte).
2. OpenDeck → Plugins → *Aus Datei installieren* (alternativ den Ordner `com.captaincooklp.steamvolume.sdPlugin` in den OpenDeck-Plugin-Ordner kopieren).
3. Die Aktion **Spiel-Lautstärke** auf einen Drehregler legen.

### Linux-Voraussetzungen
- `pactl` muss installiert sein (Paket `pulseaudio-utils` bzw. `libpulse`; funktioniert auch mit PipeWire über `pipewire-pulse`).
- Steam-Ordner werden automatisch gesucht: `~/.steam/steam`, `~/.local/share/Steam` und Flatpak (`~/.var/app/com.valvesoftware.Steam/.local/share/Steam`).
- Steam als Flatpak oder Snap: Die Prozess-IDs im Sandkasten passen evtl. nicht zu denen außerhalb; dann wird ggf. kein Spiel erkannt.

## Bauen
```
cargo test
cargo build --release   # auf Windows: steamvolume.exe, auf Linux: steamvolume
```
Ordner `com.captaincooklp.steamvolume.sdPlugin` + `steamvolume.exe` + `steamvolume` ergibt das Plugin.

## Status / Hinweise
- Alpha. Die Audio-Anbindung (Windows und Linux) und das Zusammenspiel mit OpenDeck sind noch nicht auf echter Hardware getestet.
- Das Log-Format von `gameprocess_log.txt` wird tolerant geparst („adding PID … as a tracked process“ / „no longer tracking PID …“); bei abweichendem Format bitte eine Beispielzeile als Issue melden.
- Nicht enthalten: die geplante zweite Aktion „App-Lautstärke“ (Master/fokussierte App/feste App).

## CI & Releases
Das Plugin liegt im Monorepo [CaptainCookLP/opendeck](https://github.com/CaptainCookLP/opendeck) im Ordner `steamvolume/`. Die Workflows liegen im Wurzelordner unter `.github/workflows/`.
- **CI** (`steamvolume-ci.yml`, läuft bei Änderungen in `steamvolume/` auf `main`/`main-dev`): Plugin-Struktur prüfen, `cargo fmt`/`clippy`, Unit- und Protokolltests (Linux + Windows; die Protokolltests starten das Plugin gegen einen Fake-OpenDeck-Server), danach Linux- und Windows-Build, zusammen als ein ZIP-Artefakt.
- **Release** (`steamvolume-release.yml`), zwei Wege:
  1. Actions → *SteamVolume Release* → *Run workflow* auf `main` mit Version (z. B. `0.2.0`, optional als Vorabversion): Der Workflow setzt die Version in `Cargo.toml` und `manifest.json`, testet, baut, committet, setzt den Tag `steamvolume-v0.2.0` und veröffentlicht `SteamVolume-v0.2.0.zip` (Windows + Linux) samt SHA-256 als GitHub-Release.
  2. Tag selbst pushen (`git tag steamvolume-v0.2.0 && git push origin steamvolume-v0.2.0`): Dann muss die Version in den Dateien schon stimmen (`python3 scripts/set_version.py 0.2.0`).
- Lokal prüfen (im Ordner `steamvolume/`): `python3 scripts/validate_plugin.py && cargo test`.

## Veröffentlichung im OpenAction-Katalog
Vorbereitet nach [OpenActionAPI/plugins](https://github.com/OpenActionAPI/plugins#submitting-a-plugin):
- Eintrag für `catalogue.json`: `docs/openaction-catalogue-entry.json` (Schlüssel = Bundle-ID, `name`/`author` wie im Manifest, `ai_assisted: true`).
- Katalog-Icon: `docs/com.captaincooklp.steamvolume.png` (512 px, entspricht `icons/plugin@2x.png`).
- Voraussetzungen im GitHub-Repo: Topic `openaction`, Repo-Beschreibung identisch mit `description` im Eintrag, mindestens ein Release mit `SteamVolume-vX.Y.Z.zip`.

*Hinweis: Dieses Plugin wurde KI-unterstützt (Claude) entwickelt.*
