# SteamVolume

OpenDeck-Plugin: Ein Drehregler steuert die Lautstärke des **aktuell laufenden Steam-Spiels**.
Entwickelt für den STREONOR Stream Controller S10 (Pro), funktioniert mit jedem Gerät, das OpenDeck als Encoder meldet.

## Funktionen
- **Drehen:** Lautstärke des Spiels ± Schrittweite (1/2/5/10 %).
- **Drücken:** Stumm an/aus (abschaltbar).
- **Display:** Spielname, Prozent und Balken; „Kein Spiel“, wenn nichts läuft.
- **Spielerkennung:**
  1. `<Steam>\logs\gameprocess_log.txt` (AppID, PID; Kindprozesse werden mitgenommen)
  2. Fallback: Registry `HKCU\Software\Valve\Steam\RunningAppID` + Prozesse im Installationsordner des Spiels
- **Steam-Ordner:** automatisch (Registry/Standardpfade, inkl. weiterer Bibliotheken aus `libraryfolders.vdf`) oder im Property Inspector festlegbar.

## Installation (Windows)
1. `SteamVolume.zip` aus den GitHub-Actions-Artefakten (oder Release) herunterladen.
2. OpenDeck → Plugins → *Aus Datei installieren* (alternativ den Ordner `com.captaincooklp.steamvolume.sdPlugin` in den OpenDeck-Plugin-Ordner kopieren).
3. Die Aktion **Spiel-Lautstärke** auf einen Drehregler legen.

## Bauen
```
cargo test
cargo build --release   # Windows
```
Ordner `com.captaincooklp.steamvolume.sdPlugin` + `steamvolume.exe` ergibt das Plugin.

## Status / Hinweise
- Alpha. Die Windows-Audio-Anbindung und das Zusammenspiel mit OpenDeck sind noch nicht auf echter Hardware getestet.
- Das Log-Format von `gameprocess_log.txt` wird tolerant geparst („adding PID … as a tracked process“ / „no longer tracking PID …“); bei abweichendem Format bitte eine Beispielzeile als Issue melden.
- Nicht enthalten: die geplante zweite Aktion „App-Lautstärke“ (Master/fokussierte App/feste App).
