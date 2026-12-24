# OpenDeck Plugins

Six plugins for [OpenDeck](https://github.com/nekename/OpenDeck), the free software for stream controllers: game volume on a dial, battery levels on a key, system stats on the display and more. Each plugin can be installed on its own.

| Plugin | What it does | Runs on | Also needed |
|---|---|---|---|
| [SteamVolume](#steamvolume) | Volume of the running Steam game on a dial | Windows, Linux | Linux: `pactl` |
| [BLBattery](#blbattery) | Battery level of connected Bluetooth devices on a key | Windows, Linux | Nothing |
| [InfoScreen](#infoscreen) | CPU, RAM, GPU, time and power draw on a dial | Windows, Linux | Home Assistant, only for power draw |
| [Essentials](#essentials) | Media player, volume, open, microphone and screenshot | Windows | Nothing |
| [Shortcuts](#shortcuts) | Websites, app links, files and folders on a key, with favicon, library icon or emoji | Windows, Linux | Nothing |
| [VirtualOpenDeck](#virtualopendeck) | Virtual Ajazz controllers in the browser, no hardware required | Windows, Linux, macOS | Node.js 20 or later |

**Status:** alpha. Essentials has been tested on Windows with OpenDeck. SteamVolume, BLBattery, InfoScreen and Shortcuts have so far only been checked against a simulated OpenDeck, not with real devices.

## Installation

You need [OpenDeck](https://github.com/nekename/OpenDeck/releases/latest) 2.14 or later.

1. Download the plugin's ZIP file from the [Latest releases](#latest-releases) table. You don't need to unpack it.
2. In OpenDeck, click **Plugins** → **Install from file** and select the ZIP file.
3. Drag the plugin's action onto a key or dial, then click it to open its settings.

For VirtualOpenDeck, instead of step 3, first add a device at <http://127.0.0.1:8765/>.

The full guide, including setup, updating and troubleshooting, is on the [website](https://captaincooklp.github.io/opendeck/).

## Latest releases

<!-- releases:start -->
| Plugin | Latest version | Date | Download | Versions |
|---|---|---|---|---|
| [BLBattery](blbattery/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/blbattery-v0.2.0) | 2026-12-23 | [BLBattery-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/blbattery-v0.2.0/BLBattery-v0.2.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=blbattery) |
| [Essentials](essentials/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/essentials-v0.2.0) | 2026-12-23 | [Essentials-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/essentials-v0.2.0/Essentials-v0.2.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=essentials) |
| [InfoScreen](infoscreen/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/infoscreen-v0.2.0) | 2026-12-23 | [InfoScreen-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/infoscreen-v0.2.0/InfoScreen-v0.2.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=infoscreen) |
| [Shortcuts](shortcuts/) | no release yet | | | |
| [SteamVolume](steamvolume/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/steamvolume-v0.2.0) | 2026-12-23 | [SteamVolume-v0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/steamvolume-v0.2.0/SteamVolume-v0.2.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=steamvolume) |
| [VirtualOpenDeck](virtualopendeck/) | [v0.2.0](https://github.com/CaptainCookLP/opendeck/releases/tag/virtualopendeck-v0.2.0) | 2026-12-23 | [dev.virtualopendeck-0.2.0.zip](https://github.com/CaptainCookLP/opendeck/releases/download/virtualopendeck-v0.2.0/dev.virtualopendeck-0.2.0.zip) | [all](https://github.com/CaptainCookLP/opendeck/releases?q=virtualopendeck) |
<!-- releases:end -->

This table is updated automatically after every release, please don't edit it by hand.

## The plugins

Click an image to open the full documentation. The images are previews. Except for VirtualOpenDeck, they show the German interface. Fonts and spacing may differ slightly on your device.

### SteamVolume

A dial controls the volume of the Steam game that is currently running. The game is detected automatically.

- **Rotate:** change the volume
- **Press:** toggle mute

[![SteamVolume: display states and settings](steamvolume/docs/vorschau.png)](steamvolume/README.md)

### BLBattery

A key shows the battery level of your connected Bluetooth devices, from red through yellow to green.

- **Press:** next device, or switch automatically if you prefer

[![BLBattery: key states and settings](blbattery/docs/vorschau.png)](blbattery/README.md)

### InfoScreen

A dial flips through CPU, RAM, GPU, time and the power draw of a smart plug from Home Assistant.

- **Rotate:** change page
- **Press:** start or stop automatic switching

[![InfoScreen: display pages and settings](infoscreen/docs/vorschau.png)](infoscreen/README.md)

### Essentials

Five standard features for Windows (Windows 10 version 1809 or later) in one plugin.

- **Media Player:** play/pause with cover and title, next, previous, stop
- **Volume:** up, down and mute as keys or on a dial
- **Open:** programs, files, folders and websites, programs and folders can also be closed
- **Microphone:** mute, with a status color
- **Screenshot:** screen, window or region

[![Essentials: keys, dial display and settings](essentials/docs/vorschau.png)](essentials/README.md)

### Shortcuts

A key opens a website, an app link such as `steam://…`, a file or a folder.

- **Icon:** the favicon of the page, an icon from the [selfh.st](https://selfh.st/icons/) library or an emoji
- **Press:** open in your default browser or program

[![Shortcuts: keys and settings](shortcuts/docs/vorschau.png)](shortcuts/README.md)

### VirtualOpenDeck

Provides virtual Ajazz controllers (AKP03, AKP05, AKP153) that you operate in the browser. OpenDeck treats them like real devices. You can change the port of the web interface with the settings key. The web interface is in English, or in German if your browser is set to German.

[![VirtualOpenDeck: web interface, settings key and settings](virtualopendeck/docs/vorschau.png)](virtualopendeck/README.md)

## Development

VirtualOpenDeck is written in JavaScript (Node.js), the other plugins in Rust. Each plugin has its own folder and is built and tested there:

```bash
# SteamVolume, BLBattery, InfoScreen, Essentials and Shortcuts
cd steamvolume
python3 scripts/validate_plugin.py
cargo test                # BLBattery needs dbus-daemon for this on Linux
cargo build --release
```

```bash
# VirtualOpenDeck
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

### Contributing

Please report bugs and ideas as an [issue](https://github.com/CaptainCookLP/opendeck/issues), ideally with the plugin, its version and your operating system.

Development happens on `main-dev`, and pull requests go there. `main` is the stable branch that releases are built from. A plugin's CI only runs when something changes in its folder or its CI workflow.

### Publishing a release

Go to **Actions** → *&lt;Plugin&gt; Release* → **Run workflow**, select the `main` branch and enter the new version (`X.Y.Z`). The workflow sets the version, runs the tests, builds the ZIP, creates the tag `<plugin>-vX.Y.Z` and publishes the release with a SHA-256 checksum. If a run fails, start it again with the same version. Several plugins can be released at the same time.

Alternatively, push a tag yourself, for example `steamvolume-v0.3.0`. The version in the files must already match.

The *README Releases* workflow (`readme-releases.yml`) then enters the version in the table above and on the website. You can also start it by hand.

### Website

The site is available in English (`index.html`, default) and German (`de/index.html`). Text changes belong in both files. Styles, script and images are in `website/`. GitHub Pages publishes the site from `main`, so changes only appear after merging. To preview it, just open `index.html` in a browser.

### Adding a plugin

- In `readme-releases.yml`, add the name of the new release workflow under `workflows`. The row in the release table is then created automatically.
- In both `index.html` and `de/index.html`, add a section with the markers `release:<plugin>` and `version:<plugin>`.
- In this README, extend the overview and [The plugins](#the-plugins).

## License

[MIT](LICENSE). The plugins were created with the help of AI (Claude). This is an independent project and is not affiliated with OpenDeck, Valve, Ajazz or Elgato.
