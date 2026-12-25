# OpenDeck Plugins

Seven plugins for [OpenDeck](https://github.com/nekename/OpenDeck), the free software for stream controllers: game volume on a dial, battery levels on a key, system stats on the display, Discord voice chat and more. Each plugin can be installed on its own.

| Plugin | What it does | Runs on | Also needed |
|---|---|---|---|
| [GameFader](#gamefader) | Volume of the running Steam game on a dial | Windows, Linux | Linux: `pactl` |
| [JuiceBox](#juicebox) | Battery level of connected Bluetooth devices on a key | Windows, Linux | Nothing |
| [GlanceDial](#glancedial) | CPU, RAM, GPU, time and power draw on a dial | Windows, Linux | Home Assistant, only for power draw |
| [SwissDeck](#swissdeck) | Media player, volume, open, microphone and screenshot | Windows | Nothing |
| [HopKey](#hopkey) | Websites, app links, files and folders on a key, with favicon, library icon or emoji | Windows, Linux | Nothing |
| [VoiceDial](#voicedial) | Discord microphone and the volume of every person in the voice chat | Windows, Linux | Your own free Discord application |
| [GhostDeck](#ghostdeck) | Virtual Ajazz controllers in the browser, no hardware required | Windows, Linux, macOS | Node.js 20 or later |

**Status:** alpha. SwissDeck (on Windows), HopKey and VoiceDial have been tested with OpenDeck. GameFader, JuiceBox and GlanceDial have so far only been checked against a simulated OpenDeck, not with real devices.

## Installation

You need [OpenDeck](https://github.com/nekename/OpenDeck/releases/latest) 2.14 or later.

1. Download the plugin's ZIP file from the [Latest releases](#latest-releases) table. You don't need to unpack it.
2. In OpenDeck, click **Plugins** → **Install from file** and select the ZIP file.
3. Drag the plugin's action onto a key or dial, then click it to open its settings.

For GhostDeck, instead of step 3, first add a device at <http://127.0.0.1:8765/>.

The plugins used to have other names: GameFader was SteamVolume, JuiceBox was BLBattery, GlanceDial was InfoScreen, SwissDeck was Essentials and GhostDeck was VirtualOpenDeck. Older releases still show the old name. Updating works as usual, and your keys and settings are kept.

The full guide, including setup, updating and troubleshooting, is on the [website](https://captaincooklp.github.io/opendeck/).

## Latest releases

<!-- releases:start -->
| Plugin | Latest version | Date | Download | Versions |
|---|---|---|---|---|
| [JuiceBox](blbattery/) | [v0.4.0](https://github.com/CaptainCookLP/opendeck/releases/tag/blbattery-v0.4.0) | 2026-12-24 | [JuiceBox-v0.4.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/blbattery-v0.4.0/JuiceBox-v0.4.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=blbattery) |
| [SwissDeck](essentials/) | [v0.4.1](https://github.com/CaptainCookLP/opendeck/releases/tag/essentials-v0.4.1) | 2026-12-25 | [SwissDeck-v0.4.1.zip](https://github.com/CaptainCookLP/opendeck/releases/download/essentials-v0.4.1/SwissDeck-v0.4.1.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=essentials) |
| [GlanceDial](infoscreen/) | [v0.4.0](https://github.com/CaptainCookLP/opendeck/releases/tag/infoscreen-v0.4.0) | 2026-12-24 | [GlanceDial-v0.4.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/infoscreen-v0.4.0/GlanceDial-v0.4.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=infoscreen) |
| [HopKey](shortcuts/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/shortcuts-v0.2.0) | 2026-12-24 | [HopKey-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/shortcuts-v0.2.0/HopKey-v0.2.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=shortcuts) |
| [GameFader](steamvolume/) | [v0.4.0](https://github.com/CaptainCookLP/opendeck/releases/tag/steamvolume-v0.4.0) | 2026-12-24 | [GameFader-v0.4.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/steamvolume-v0.4.0/GameFader-v0.4.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=steamvolume) |
| [GhostDeck](virtualopendeck/) | [v0.4.0](https://github.com/CaptainCookLP/opendeck/releases/tag/virtualopendeck-v0.4.0) | 2026-12-24 | [GhostDeck-v0.4.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/virtualopendeck-v0.4.0/GhostDeck-v0.4.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=virtualopendeck) |
| [VoiceDial](voicedial/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/voicedial-v0.2.0) | 2026-12-24 | [VoiceDial-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/voicedial-v0.2.0/VoiceDial-v0.2.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=voicedial) |
<!-- releases:end -->

This table is updated automatically after every release, please don't edit it by hand.

## The plugins

Click an image to open the full documentation. The images are previews. Except for GhostDeck, they show the German interface. Fonts and spacing may differ slightly on your device.

### GameFader

A dial controls the volume of the Steam game that is currently running. The game is detected automatically.

- **Rotate:** change the volume
- **Press:** toggle mute

[![GameFader: display states and settings](steamvolume/docs/vorschau.png)](steamvolume/README.md)

### JuiceBox

A key shows the battery level of your connected Bluetooth devices, from red through yellow to green.

- **Press:** next device, or switch automatically if you prefer

[![JuiceBox: key states and settings](blbattery/docs/vorschau.png)](blbattery/README.md)

### GlanceDial

A dial flips through CPU, RAM, GPU, time and the power draw of a smart plug from Home Assistant.

- **Rotate:** change page
- **Press:** start or stop automatic switching

[![GlanceDial: display pages and settings](infoscreen/docs/vorschau.png)](infoscreen/README.md)

### SwissDeck

Five standard features for Windows (Windows 10 version 1809 or later) in one plugin.

- **Media Player:** play/pause with cover and title, next, previous, stop
- **Volume:** up, down and mute as keys or on a dial
- **Open:** programs, files, folders and websites, programs and folders can also be closed, plus commands and your own logos
- **Microphone:** mute, with a status color
- **Screenshot:** screen, window or region

[![SwissDeck: keys, dial display and settings](essentials/docs/vorschau.png)](essentials/README.md)

### HopKey

A key opens a website, an app link such as `steam://…`, a file or a folder.

- **Icon:** the favicon of the page, an icon from the [selfh.st](https://selfh.st/icons/) library or an emoji
- **Press:** open in your default browser or program

[![HopKey: keys and settings](shortcuts/docs/vorschau.png)](shortcuts/README.md)

### VoiceDial

Keys show who is in your Discord voice chat, and a dial controls how loud each person is for you.

- **Microphone:** mute yourself in Discord, with a status color
- **Person:** one key per person with name, avatar and a ring while speaking, press to select
- **Person volume:** turn for 0 to 200%, press to mute the selected person

[![VoiceDial: keys, dial display and settings](voicedial/docs/vorschau.png)](voicedial/README.md)

### GhostDeck

Provides virtual Ajazz controllers (AKP03, AKP05, AKP153) that you operate in the browser. OpenDeck treats them like real devices. You can change the port of the web interface with the settings key. The web interface is in English, or in German if your browser is set to German.

[![GhostDeck: web interface, settings key and settings](virtualopendeck/docs/vorschau.png)](virtualopendeck/README.md)

## Development

GhostDeck is written in JavaScript (Node.js), the other plugins in Rust. Each plugin has its own folder and is built and tested there:

```bash
# GameFader, JuiceBox, GlanceDial, SwissDeck, HopKey and VoiceDial
cd steamvolume
python3 scripts/validate_plugin.py
cargo test                # JuiceBox needs dbus-daemon for this on Linux
cargo build --release
```

```bash
# GhostDeck
cd virtualopendeck
npm ci
npm test
npm run dev               # web interface only, without OpenDeck
```

```text
<plugin>/                  Source code, docs and scripts of a plugin
<plugin>/*.sdPlugin/       Plugin folder for OpenDeck (manifest, icons, settings)
.github/                   CI and releases
index.html, de/, website/  Website
```

Folders, tags and workflow file names (e.g. `steamvolume`) keep the original names. Plugin IDs have the form `io.github.captaincooklp.<name>`. OpenDeck uses them to match existing keys and settings, so please don't change them again. The displayed name is set in the manifest, the language files and as `NAME` in the release workflow.

### Contributing

Please report bugs and ideas as an [issue](https://github.com/CaptainCookLP/opendeck/issues), ideally with the plugin, its version and your operating system.

Development happens on `main-dev`, and pull requests go there. `main` is the stable branch that releases are built from. A plugin's CI only runs when something changes in its folder or its CI workflow.

### Publishing a release

Go to **Actions** → *&lt;Plugin&gt; Release* → **Run workflow**, select the `main` branch and enter the new version (`X.Y.Z`). The workflow sets the version, runs the tests, builds the ZIP, creates the tag `<plugin>-vX.Y.Z` and publishes the release with a SHA-256 checksum. If a run fails, start it again with the same version. Several plugins can be released at the same time.

Alternatively, push a tag yourself, for example `steamvolume-v0.3.0`. The version in the files must already match.

The *README Releases* workflow (`readme-releases.yml`) then enters the version in the table above and on the website. You can also start it by hand.

#### Store repositories

The OpenDeck plugin store needs one repository per plugin, named `opendeck-<name>` (for example `opendeck-swissdeck`). The *Store Repos* workflow (`store-repos.yml`) copies the source and files of each new stable release there and tags it `vX.Y.Z`. Development stays in this repository, changes made in a store repository are overwritten.

- It needs the secret `STORE_REPOS_TOKEN`, a fine-grained token with *Contents: Read and write* for the store repositories only.
- Each store repository must be public, have the topic `openaction` and use the `description` from `<plugin>/docs/openaction-catalogue-entry.json`. The workflow warns if something is missing.
- To copy existing releases, start the workflow by hand and choose a plugin.

### Website

The site is available in English (`index.html`, default) and German (`de/index.html`). Text changes belong in both files. Styles, script and images are in `website/`. GitHub Pages publishes the site from `main`, so changes only appear after merging. To preview it, just open `index.html` in a browser.

### Adding a plugin

- In `readme-releases.yml`, add the name of the new release workflow under `workflows`. The row in the release table is then created automatically.
- In `store-repos.yml`, add the workflow under `workflows` and the folder under `options`. Create the public repository `opendeck-<name>`, give the token access to it and add `<plugin>/docs/openaction-catalogue-entry.json`.
- In both `index.html` and `de/index.html`, add a section with the markers `release:<plugin>` and `version:<plugin>`.
- In this README, extend the overview and [The plugins](#the-plugins).

## License

[MIT](LICENSE). The plugins were created with the help of AI (Claude). This is an independent project and is not affiliated with OpenDeck, Valve, Discord, Ajazz or Elgato.
