# Essentials

OpenDeck-Plugin mit Standardfunktionen für **Windows** (ab Windows 10, Version 1809): fünf Aktionen in der Kategorie **Essentials**.

![Essentials: Tasten, Drehregler-Display und Einstellungen](docs/vorschau.png)

## Aktionen

### Media Player
Eine Taste für Play/Pause (mit Cover, Titel und Interpret), Vor, Zurück oder Stopp. Gesteuert wird die App, die Windows gerade als aktiv meldet, oder eine fest gewählte. Was die App nicht anbietet, bleibt grau. Die Angaben kommen aus der Mediensteuerung von Windows, das Plugin braucht also keinen Zugang zu Spotify & Co.

### Lautstärke
- **Taste:** Lauter, Leiser oder Stumm. Gedrückt halten ändert die Lautstärke fortlaufend.
- **Drehregler:** Drehen ändert die Lautstärke um 1, 2, 5 oder 10 % pro Raster, Drücken schaltet stumm (abschaltbar).
- Lauter stellen hebt Stumm auf. Geregelt wird die Standardausgabe oder ein gewähltes Gerät.

### Öffnen
Öffnet Programme, Dateien, Ordner und Webseiten. Bei Programmen zeigt die Taste das Symbol und ob es läuft.

- **Drücken** bei Programmen und Ordnern: öffnen und wieder schließen, nach vorn holen, nur öffnen oder nur schließen. Dateien und Webseiten werden nur geöffnet, weil sich einzelne Dateien und Browser-Tabs nicht zuverlässig schließen lassen.
- **Schließen** entspricht dem X am Fenster: Bei ungespeicherten Änderungen fragt das Programm nach. Läuft es ohne Fenster im Infobereich weiter, öffnet der nächste Druck es wieder.
- Explorer-Fenster mit mehreren Tabs bleiben offen und kommen nach vorn, damit die anderen Ordner nicht mit zugehen.
- **Programme** gehen als EXE, Verknüpfung, Name (`notepad.exe`) oder Pfad mit Variablen (`%APPDATA%\…`). Store-Apps gehen über `shell:AppsFolder\<App-ID>`.
- **Prozessname:** nur nötig, wenn „Läuft“ nicht erkannt wird, weil ein Programm über einen anderen Prozess startet, sowie bei Store-Apps.

### Mikrofon
Schaltet das Mikrofon in Windows stumm, also für alle Programme, und zeigt den Status in einstellbaren Farben. Beim Standardmikrofon wird auch das Standardgerät für Kommunikation umgeschaltet. Der Stumm-Knopf in Discord oder Teams ändert sich dabei nicht. Möglich sind Umschalten, nur stumm, nur einschalten und „Sprechen, solange gedrückt“.

### Screenshot
- **Ganzer Bildschirm** (Hauptbildschirm, ein bestimmter oder alle) und **aktives Fenster**: als PNG im gewählten Ordner, in der Zwischenablage oder beides. Standardordner ist `Bilder\Screenshots`.
- **Bereich:** startet das Snipping Tool von Windows. Es kopiert immer in die Zwischenablage; das Plugin speichert das Bild zusätzlich im Ordner. Je nach Einstellung legt Windows 11 selbst noch eine Kopie ab.
- Mit HDR können Farben im Screenshot blasser aussehen.

## Sprachen
Wie OpenDeck selbst: Englisch, Deutsch, Koreanisch, Portugiesisch (Brasilien), Schwedisch, Ukrainisch (Fallback: Englisch).

## Installation
Der Drehregler nutzt ein eigenes Display-Layout und braucht dafür OpenDeck ab 2.14 (Geräte aus Geräte-Plugins, z. B. Ajazz), für das Stream Deck + ab 2.13.

1. `Essentials-vX.Y.Z.zip` aus den [Releases](https://github.com/CaptainCookLP/opendeck/releases?q=essentials) herunterladen (Test-Builds: Actions → *Essentials CI* → Artefakte).
2. OpenDeck → Plugins → *Aus Datei installieren*.
3. Eine Aktion aus der Kategorie **Essentials** auf eine Taste legen, **Lautstärke** auch auf einen Drehregler.

## Bauen
```
cargo test
cargo build --release   # essentials.exe
```
Ordner `com.captaincooklp.essentials.sdPlugin` + `essentials.exe` ergibt das Plugin. Unter Linux baut und testet das Projekt mit einem Ersatz für Windows (`src/platform/fake.rs`).

## Status
Alpha, noch nicht auf echter Hardware getestet. Die CI prüft unter Windows eine echte Mediensitzung, Screenshots sowie das Öffnen und Schließen eines Programms. Lautstärke und Mikrofon kann sie nicht prüfen, weil dort Audiogeräte fehlen.

## CI & Releases
- **CI** (`essentials-ci.yml`): Plugin-Struktur, `cargo fmt`/`clippy`, Tests unter Linux und Windows, Windows-Build als ZIP-Artefakt.
- **Release** (`essentials-release.yml`): Actions → *Essentials Release* → *Run workflow* auf `main` mit Version, oder einen passenden Tag `essentials-vX.Y.Z` pushen.
- Lokal prüfen (im Ordner `essentials/`): `python3 scripts/validate_plugin.py && cargo test`.

Der Eintrag für den OpenAction-Katalog liegt in `docs/openaction-catalogue-entry.json`.
