# VirtualOpenDeck

OpenDeck device plugin that provides **virtual stream controllers**. The devices appear in OpenDeck like real hardware, and you operate them in a web interface in the browser (keys, dials, display images, brightness).

The web interface and the name of the action are only available in German so far. This README gives the German labels with a translation.

![VirtualOpenDeck: web interface, settings key and settings](docs/vorschau.png)

| Models | Keys | Dials | Layout in OpenDeck |
|---|---|---|---|
| Ajazz AKP03 / AKP03E / AKP03R | 6 LCD + 3 hardware keys | 3 | 3 rows × 3 columns |
| Ajazz AKP05 / AKP05E / AKP05E Pro | 10 LCD + touch strip with 4 displays | 4 | 2 × 5 (+ 4 dials, OpenDeck type “StreamDeck Plus”) |
| Ajazz AKP153 / AKP153E / AKP153R | 18 LCD | – | 3 × 6 |

The layouts match the real OpenDeck plugins (`opendeck-akp03`, `opendeck-akp05`, `opendeck-akp153`). To change them, edit `dev.virtualopendeck.sdPlugin/lib/models.js`.

## Installation

Requires Node.js 20 or later. There are no npm dependencies.

1. Download the ZIP file from the [releases](https://github.com/CaptainCookLP/opendeck/releases?q=virtualopendeck).
2. OpenDeck → Plugins → *Install from file*.

Alternatively, copy the folder `dev.virtualopendeck.sdPlugin` into the OpenDeck plugin directory (Linux: `~/.config/opendeck/plugins/`, Windows: `%appdata%\opendeck\plugins\`, macOS: `~/Library/Application Support/opendeck/plugins/`) and restart OpenDeck.

On first start, the plugin opens the interface by itself. Otherwise go to <http://127.0.0.1:8765/> (if the port is taken, the next free one, or `VIRTUAL_DECK_PORT`). Choose a model there and click **Hinzufügen** (Add). Devices are kept across restarts (`devices.json` in the plugin folder).

**Updating:** Installing a new version replaces the plugin folder, including your virtual devices and the port. Before updating, copy `devices.json` and, if present, `settings.json` from the plugin folder, put them back afterwards and restart OpenDeck.

## Changing the port (settings key)

In OpenDeck, drag the **Einstellungen** (Settings) action from *Hardware → VirtualOpenDeck* onto a key. The key shows the current port. In the key's settings you can enter a new port (1024–65535) and confirm it with **Apply**. The interface switches to the new port immediately and open browser tabs are redirected. If the port is taken, the old one stays active and a message appears. The port is stored in `settings.json` in the plugin folder and takes precedence over `VIRTUAL_DECK_PORT`. Pressing the key opens the interface in the browser.

## Controls

- Key: click (hold = long press)
- Dial: drag the ring, use the mouse wheel or ◀ ▶ to rotate; click the cap to press
- One tab per device, zoom and key numbers can be set at the top
- Images and titles set by OpenDeck are shown live; brightness dims the display

## Release

The plugin lives in the monorepo [CaptainCookLP/opendeck](https://github.com/CaptainCookLP/opendeck) in the `virtualopendeck/` folder. Downloads: [releases tagged `virtualopendeck-vX.Y.Z`](https://github.com/CaptainCookLP/opendeck/releases?q=virtualopendeck).

Actions → **VirtualOpenDeck Release** → *Run workflow* on `main` → enter a version (e.g. `0.2.0`). The workflow sets the version in `manifest.json` and `package.json`, builds `VirtualOpenDeck-v0.2.0.zip` with its SHA-256, commits, tags `virtualopendeck-v0.2.0` and publishes the GitHub release with generated notes. Alternatively, push a tag `virtualopendeck-vX.Y.Z` (the version must match the files). If `main` is protected, the bot must be allowed to push there. The CI (`virtualopendeck-ci.yml`) tests every push/PR with changes in `virtualopendeck/` on Node 20 and 22.

Locally (in the `virtualopendeck/` folder): `scripts/package.sh` builds the ZIP in `dist/`.

## Development

```bash
npm install
npm test        # E2E test with a mock OpenDeck
npm run dev     # UI only, without OpenDeck
```

The interface only listens on `127.0.0.1`. Note on the protocol: device IDs start with the namespace `vd` (manifest `DeviceNamespace`).
