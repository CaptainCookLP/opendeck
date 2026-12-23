# BLBattery

OpenDeck-Plugin für Windows und Linux: Ein Button zeigt den Akkustand deiner verbundenen Bluetooth-Geräte, mit passendem Icon, Prozentwert in Ampelfarbe, Balken und Gerätename.

![BLBattery: Button-Zustände und Einstellungen](docs/vorschau.png)

## Funktionen
- **Nur Geräte mit lesbarem Akku:** Ein Gerät erscheint erst auf dem Button, wenn ein gültiger Wert (0 bis 100 %) gelesen wurde. Die Einstellungen listen alle verbundenen Geräte auf, auch die ohne lesbaren Akku.
- **Umschalten:** Ein Tastendruck zeigt das nächste Gerät. Die Punkte am unteren Rand zeigen, welches Gerät gerade zu sehen ist.
- **Timer:** Auf Wunsch schaltet der Button alle 3, 5, 10, 15, 30 oder 60 Sekunden weiter. Ein Tastendruck startet die Zeit neu.
- **Drei Farbbereiche:** Standard ist rot bis 20 %, gelb bis 50 %, darüber grün. Grenzen und Farben sind pro Button einstellbar.
- **Icons:** Maus, Tastatur, Headset, Gamepad, Lautsprecher, Telefon, Uhr und Stift, sonst das Bluetooth-Symbol. Der Typ kommt aus den Bluetooth-Angaben des Geräts, ersatzweise aus dem Namen.
- Geräte und Akkustände werden alle 10 Sekunden aktualisiert.

## Woher der Akkustand kommt
- **Windows:** zuerst die Geräteeigenschaft `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2` (z. B. Headsets über das Freisprechprofil), sonst direkt vom Gerät über den Battery Service (Bluetooth LE, höchstens alle 2 Minuten).
- **Linux:** BlueZ über D-Bus (`org.bluez.Battery1`), sonst der Kernel (`/sys/class/power_supply`, z. B. Gamepads). Je nach BlueZ-Version und Gerät muss für Headsets `Experimental = true` in `/etc/bluetooth/main.conf` stehen.

Geräte mit eigenem USB-Funkempfänger (z. B. Logitech Bolt/Unifying) sind keine Bluetooth-Geräte und erscheinen nicht.

## Installation
1. `BLBattery-vX.Y.Z.zip` aus den [Releases](https://github.com/CaptainCookLP/opendeck/releases?q=blbattery) herunterladen (Test-Builds: Actions → *BLBattery CI* → Artefakte).
2. OpenDeck → Plugins → *Aus Datei installieren*.
3. Die Aktion **Bluetooth-Akku** (Kategorie BLBattery) auf einen Button legen.

## Entwicklung
```
cargo test              # unter Linux wird dbus-daemon gebraucht (nachgebautes BlueZ)
cargo build --release
python3 scripts/validate_plugin.py
```
Releases: Actions → *BLBattery Release* auf `main` mit Versionsnummer starten, siehe [README im Wurzelordner](../README.md).

## Status
Alpha. Getestet gegen ein nachgebautes OpenDeck und BlueZ, noch nicht mit echten Bluetooth-Geräten.

*Hinweis: Dieses Plugin wurde KI-unterstützt (Claude) entwickelt.*
