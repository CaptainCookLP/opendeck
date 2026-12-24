# GlanceDial

*Formerly InfoScreen. The folder and tags keep the old name. It has a new plugin ID since v0.4.0, so OpenDeck treats it as a new plugin: add its actions to your keys again, then remove the old version.*

OpenDeck plugin for Windows and Linux: a dial with a display flips through info pages.

![GlanceDial: display pages and settings](docs/vorschau.png)

## Pages
- **CPU**, **RAM** and **GPU:** Usage in percent with a bar. By default, green up to 60%, yellow up to 85% and red above that. Limits and colors can be changed.
- **Time** with date.
- **Power draw** of a smart plug through Home Assistant. The page appears once a sensor has been selected.

Each page can be turned off in the settings. The dots at the bottom show which page you are on.

## Controls
- **Rotate:** Change the page by hand. This stops automatic switching if it is running.
- **Press:** Start or stop automatic switching (every 3 to 60 seconds, 5 by default). While it is running, two arrows are shown at the top right. The state is kept after a restart.

## Where the values come from
You don't need to install anything else.
- **GPU on Windows:** Windows performance counters, as in Task Manager (NVIDIA, AMD and Intel, Windows 10 version 1709 or later).
- **GPU on Linux:** AMD through the kernel, NVIDIA through the proprietary driver. Intel GPUs are not supported on Linux, the page then shows “Not readable”.
- With several graphics cards, the one with the highest load counts.
- Usage is refreshed every second, power draw every 5 seconds.

## Setting up Home Assistant
1. In Home Assistant: your profile → Security → Long-lived access tokens → Create token.
2. In the action's settings, enter the address (e.g. `http://homeassistant.local:8123`) and the token, then click **Connect and load sensors**.
3. Select the power sensor of the smart plug (unit W or kW).

The address and token apply to all dials. OpenDeck stores them unencrypted in its configuration folder.

## Installation
Requires OpenDeck 2.14 or later (the first version that also shows encoder layouts on devices from device plugins, e.g. Ajazz), or 2.13 or later for the Stream Deck +.

1. Download `GlanceDial-vX.Y.Z.zip` from the [releases](https://github.com/CaptainCookLP/opendeck/releases?q=infoscreen) (test builds: Actions → *GlanceDial CI* → Artifacts).
2. OpenDeck → Plugins → *Install from file*.
3. Drag the **Info pages** action (category GlanceDial) onto a dial.

## Development
```bash
cargo test
cargo build --release
python3 scripts/validate_plugin.py
```
Releases: start Actions → *GlanceDial Release* on `main` with a version number, see the [main README](../README.md#publishing-a-release).

## Status
Alpha. Tested against a simulated OpenDeck and Home Assistant, not yet with real hardware.

*Note: This plugin was developed with the help of AI (Claude).*
