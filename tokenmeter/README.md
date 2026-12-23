# TokenMeter

OpenDeck-Plugin für Windows und Linux: Ein Button zeigt den Verbrauch von Claude Code, zum Beispiel die Auslastung des 5-Stunden-Limits. Ein Druck öffnet die Claude-App oder ein eigenes Programm.

![TokenMeter: Button-Zustände und Einstellungen](docs/vorschau.png)

## Funktionen
- **Anzeigen:** 5-Stunden-Limit (Standard), Wochenlimit, beide Limits, Tokens heute, Kontext der letzten Sitzung oder geschätzte Kosten heute.
- **Mit API-Key statt Abo:** Limits gibt es nur im Abo. Ohne Limits zeigt der Button automatisch die Kosten von heute.
- **Drei Farbbereiche:** Standard ist grün bis 60 %, gelb bis 85 %, darüber rot. Grenzen und Farben sind pro Button einstellbar.
- **Alter der Werte:** Limits, die älter als 30 Minuten sind, erscheinen grau mit ihrem Alter. Ist ein Zeitfenster abgelaufen, steht dort „zurückgesetzt“, bis Claude Code einen neuen Wert meldet.
- **Beim Drücken:** Claude-App, Claude Code im Terminal, Claude Code in VS Code, Nutzungsseite im Browser, ein eigenes Programm (auch Datei, Ordner oder Link) mit Parametern oder nichts. Claude-App und Terminal öffnen eine neue Sitzung.

## Installation
1. `TokenMeter-vX.Y.Z.zip` aus den [Releases](https://github.com/CaptainCookLP/opendeck/releases?q=tokenmeter) herunterladen (Test-Builds: Actions → *TokenMeter CI* → Artefakte).
2. OpenDeck → Plugins → *Aus Datei installieren*.
3. Die Aktion **Claude-Code-Verbrauch** (Kategorie TokenMeter) auf einen Button legen.
4. In den Einstellungen des Buttons **Verbindung einrichten** drücken und eine neue Claude-Code-Sitzung starten. Nach der ersten Antwort erscheinen Werte.

Benötigt Claude Code ab Version 2.1.287 (`claude --version`, in der Claude-App `/status` in einer lokalen Code-Sitzung).

## Woher die Werte kommen
*Verbindung einrichten* legt einen [Mod](https://code.claude.com/docs/en/plugins/mods/overview) (Quelltext: [`claude-mod/`](claude-mod/)) unter `~/.claude/skills/tokenmeter` ab. Claude Code lädt ihn in neuen Sitzungen im Terminal, im Code-Bereich der Claude-App und in VS Code. Er schreibt nach jeder Antwort die Werte der Sitzung nach `~/.tokenmeter/sessions/`, und der Button liest sie von dort.

- Gespeichert werden nur Zahlen und Zeitpunkte, keine Prompts, Antworten oder Zugangsdaten. Das Plugin selbst fragt nichts im Internet ab.
- Dateien, die acht Tage nicht geändert wurden, löscht das Plugin.
- *Verbindung entfernen* löscht den Mod wieder.

**Gut zu wissen**
- Neue Werte gibt es nur, während Claude Code auf diesem PC benutzt wird. Sitzungen in der Cloud, in WSL oder per SSH werden nicht gezählt.
- „Tokens heute“ zählt Eingabe, Ausgabe und neu in den Cache geschriebene Tokens. Aus dem Cache gelesene Tokens zählen nicht mit.
- Die Kosten sind eine Schätzung von Claude Code und können von der Rechnung abweichen. Im Abo werden sie nicht berechnet.

## Entwicklung
```
cargo test
cargo build --release
python3 scripts/validate_plugin.py
claude plugin validate claude-mod
claude plugin test claude-mod
```
Releases: Actions → *TokenMeter Release* auf `main` mit Versionsnummer starten, siehe [README im Wurzelordner](../README.md).

## Status
Alpha. Getestet gegen ein nachgebautes OpenDeck und mit simulierten Claude-Code-Ereignissen, noch nicht mit einer echten Sitzung unter Windows.

*Hinweis: Dieses Plugin wurde KI-unterstützt (Claude) entwickelt. Es ist kein Produkt von Anthropic.*
