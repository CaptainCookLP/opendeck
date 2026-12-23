# VirtualOpenDeck

OpenDeck-Geräteplugin, das **virtuelle Stream-Controller** bereitstellt. Die Geräte erscheinen in OpenDeck wie echte Hardware; bedient werden sie in einer Weboberfläche im Browser (Tasten, Drehregler, Display-Bilder, Helligkeit).

![VirtualOpenDeck: Weboberfläche, Einstellungs-Taste und Einstellungen](docs/vorschau.png)

| Modelle | Tasten | Drehregler | Layout in OpenDeck |
|---|---|---|---|
| Ajazz AKP03 / AKP03E / AKP03R | 6 LCD + 3 Hardware-Tasten | 3 | 3 Zeilen × 3 Spalten |
| Ajazz AKP05 / AKP05E / AKP05E Pro | 10 LCD + Touch-Streifen mit 4 Displays | 4 | 2 × 5 (+ 4 Drehregler, OpenDeck-Typ „StreamDeck Plus“) |
| Ajazz AKP153 / AKP153E / AKP153R | 18 LCD | – | 3 × 6 |

Die Layouts entsprechen den echten OpenDeck-Plugins (`opendeck-akp03`, `opendeck-akp05`, `opendeck-akp153`). Anpassen: `dev.virtualopendeck.sdPlugin/lib/models.js`.

## Installation

Ordner `dev.virtualopendeck.sdPlugin` in das OpenDeck-Plugin-Verzeichnis kopieren (Linux: `~/.config/opendeck/plugins/`, Windows: `%appdata%\opendeck\plugins\`, macOS: `~/Library/Application Support/opendeck/plugins/`) und OpenDeck neu starten. Voraussetzung: Node.js ≥ 20. Keine npm-Abhängigkeiten.

Beim ersten Start öffnet das Plugin die Oberfläche selbst, sonst: <http://127.0.0.1:8765/> (bei belegtem Port der nächste freie, oder `VIRTUAL_DECK_PORT`). Dort Modell wählen → „Hinzufügen“. Geräte bleiben über Neustarts erhalten (`devices.json` im Plugin-Ordner).

## Port ändern (Einstellungs-Taste)

In OpenDeck unter *Hardware → VirtualOpenDeck* die Aktion **Einstellungen** auf eine Taste ziehen. Die Taste zeigt den aktuellen Port; im Eigenschaften-Bereich der Taste lässt sich ein neuer Port (1024–65535) eintragen und mit „Übernehmen“ setzen. Die Oberfläche wechselt sofort auf den neuen Port, offene Browser-Tabs werden umgeleitet. Ist der Port belegt, bleibt der alte aktiv und es erscheint ein Hinweis. Der Port wird in `settings.json` im Plugin-Ordner gespeichert und hat Vorrang vor `VIRTUAL_DECK_PORT`. Drücken der Taste öffnet die Oberfläche im Browser.

## Bedienung

- Taste: Klick (gedrückt halten = langer Druck)
- Drehregler: Ring ziehen, Mausrad oder ◀ ▶ = drehen; Klick auf die Kappe = Drücken
- Pro Gerät ein Tab, Zoom und Tastennummern oben einstellbar
- Bilder/Titel, die OpenDeck setzt, werden live angezeigt; Helligkeit dimmt die Anzeige

## Release

Das Plugin liegt im Monorepo [CaptainCookLP/opendeck](https://github.com/CaptainCookLP/opendeck) im Ordner `virtualopendeck/`. Downloads: [Releases mit Tag `virtualopendeck-vX.Y.Z`](https://github.com/CaptainCookLP/opendeck/releases?q=virtualopendeck).

Actions → **VirtualOpenDeck Release** → *Run workflow* auf `main` → Version eingeben (z. B. `0.2.0`). Der Workflow setzt die Version in `manifest.json` und `package.json`, baut `VirtualOpenDeck-v0.2.0.zip` samt SHA-256, committet, taggt `virtualopendeck-v0.2.0` und veröffentlicht das GitHub-Release mit generierten Notizen. Alternativ einen Tag `virtualopendeck-vX.Y.Z` pushen (Version muss zu den Dateien passen). Ist `main` geschützt, muss der Bot dort pushen dürfen. Die CI (`virtualopendeck-ci.yml`) testet bei jedem Push/PR mit Änderungen in `virtualopendeck/` auf Node 20 und 22.

Lokal (im Ordner `virtualopendeck/`): `scripts/package.sh` erzeugt das ZIP in `dist/`.

## Entwicklung

```bash
npm install
npm test        # E2E-Test mit Mock-OpenDeck
npm run dev     # nur die UI, ohne OpenDeck
```

Die Oberfläche lauscht nur auf `127.0.0.1`. Hinweis zum Protokoll: Geräte-IDs beginnen mit dem Namespace `vd` (Manifest `DeviceNamespace`).
