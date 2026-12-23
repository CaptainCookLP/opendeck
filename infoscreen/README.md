# InfoScreen

OpenDeck-Plugin für Windows und Linux: Ein Drehregler mit Display blättert durch Info-Seiten.

![InfoScreen: Display-Seiten und Einstellungen](docs/vorschau.png)

## Seiten
- **CPU**, **RAM** und **GPU:** Auslastung in Prozent mit Balken. Standard ist grün bis 60 %, gelb bis 85 %, darüber rot. Grenzen und Farben sind einstellbar.
- **Uhrzeit** mit Datum.
- **Stromverbrauch** einer smarten Steckdose über Home Assistant. Die Seite erscheint, sobald ein Sensor ausgewählt ist.

Jede Seite lässt sich in den Einstellungen abschalten. Die Punkte am unteren Rand zeigen, auf welcher Seite man ist.

## Bedienung
- **Drehen:** Seite von Hand wechseln. Ein laufender automatischer Wechsel stoppt dabei.
- **Drücken:** automatischen Wechsel starten oder stoppen (alle 3 bis 60 Sekunden, Standard 5). Solange er läuft, stehen oben rechts zwei Pfeile. Der Zustand bleibt nach einem Neustart erhalten.

## Woher die Werte kommen
Zusätzlich installiert werden muss nichts.
- **GPU unter Windows:** Leistungsindikatoren von Windows, wie im Task-Manager (NVIDIA, AMD und Intel, ab Windows 10 1709).
- **GPU unter Linux:** AMD über den Kernel, NVIDIA über den proprietären Treiber. Intel-GPUs werden unter Linux nicht unterstützt, die Seite zeigt dann „Nicht lesbar“.
- Bei mehreren Grafikkarten zählt die am stärksten ausgelastete.
- Auslastung jede Sekunde, Stromverbrauch alle 5 Sekunden.

## Home Assistant einrichten
1. In Home Assistant: eigenes Profil → Sicherheit → Langlebige Zugriffstoken → Token erstellen.
2. In den Einstellungen der Aktion Adresse (z. B. `http://homeassistant.local:8123`) und Token eintragen und **Verbinden und Sensoren laden** drücken.
3. Leistungssensor der Steckdose auswählen (Einheit W oder kW).

Adresse und Token gelten für alle Drehregler. OpenDeck speichert sie unverschlüsselt in seinem Konfigurationsordner.

## Installation
Benötigt OpenDeck ab 2.14 (ab da erscheinen Encoder-Layouts auch auf Geräten aus Geräte-Plugins, z. B. Ajazz), für das Stream Deck + ab 2.13.

1. `InfoScreen-vX.Y.Z.zip` aus den [Releases](https://github.com/CaptainCookLP/opendeck/releases?q=infoscreen) herunterladen (Test-Builds: Actions → *InfoScreen CI* → Artefakte).
2. OpenDeck → Plugins → *Aus Datei installieren*.
3. Die Aktion **Info-Seiten** (Kategorie InfoScreen) auf einen Drehregler legen.

## Entwicklung
```
cargo test
cargo build --release
python3 scripts/validate_plugin.py
```
Releases: Actions → *InfoScreen Release* auf `main` mit Versionsnummer starten, siehe [README im Wurzelordner](../README.md).

## Status
Alpha. Getestet gegen ein nachgebautes OpenDeck und Home Assistant, noch nicht mit echter Hardware.

*Hinweis: Dieses Plugin wurde KI-unterstützt (Claude) entwickelt.*
