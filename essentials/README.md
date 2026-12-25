# SwissDeck

*Formerly Essentials. The folder and tags keep the old name. It has a new plugin ID since v0.4.0, so OpenDeck treats it as a new plugin: add its actions to your keys again, then remove the old version.*

OpenDeck plugin with standard features for **Windows** (Windows 10 version 1809 or later): five actions in the **SwissDeck** category.

![SwissDeck: keys, dial display and settings](docs/vorschau.png)

## Actions

### Media Player
A key for play/pause (with cover, title and artist), next, previous or stop. It controls the app that Windows currently reports as active, or one you choose. Anything the app doesn't offer stays grayed out. The information comes from the Windows media controls, so the plugin doesn't need access to Spotify and the like.

### Volume
- **Key:** Up, down or mute. Holding the key keeps changing the volume.
- **Dial:** Rotating changes the volume by 1, 2, 5 or 10% per notch, pressing toggles mute (can be turned off).
- Turning the volume up unmutes. The action controls the default output or a device you choose.

### Open
Opens programs, files, folders and websites, and runs commands. For programs, the key shows the icon and whether the program is running.

- **Pressing the key** for programs and folders: open and close again, bring to front, open only or close only. Files and websites are only opened, because individual files and browser tabs can't be closed reliably.
- **Closing** works like the X on the window: if there are unsaved changes, the program asks. If it keeps running in the notification area without a window, the next press opens it again.
- Explorer windows with several tabs stay open and come to the front, so that the other folders aren't closed as well.
- **Programs** can be given as an EXE, a shortcut, a name (`notepad.exe`) or a path with variables (`%APPDATA%\…`). Store apps work through `shell:AppsFolder\<App-ID>`.
- **Command:** runs a command line with arguments on every press, for example `powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\Scripts\Start.ps1"`. It works like typing it in the Command Prompt, so `|`, `>` and `%APPDATA%` work too, and paths with spaces need quotes. The working folder is your user folder. The console window stays hidden unless you turn on *Show console window*. The key shows “Running” until the command ends, and a warning if it ends with an error (exit code other than 0).
- **Logo:** your own image (PNG, JPG, SVG, WebP, GIF, BMP or ICO) instead of the icon, for every type. GIFs aren't animated. Turn off *Show name* and *Show status* to fill the whole key with it.
- **Process name:** only needed if “Running” isn't detected because a program starts through a different process, and for Store apps.

### Microphone
Mutes the microphone in Windows, so for all programs, and shows the status in colors you can choose. For the default microphone, the default communications device is switched as well. The mute button in Discord or Teams doesn't change with it. Available modes are toggle, mute only, unmute only and “Talk while pressed”.

### Screenshot
- **Full screen** (main display, a specific one or all) and **active window**: saved as a PNG in the chosen folder, copied to the clipboard, or both. The default folder is `Pictures\Screenshots`.
- **Region:** starts the Windows Snipping Tool. It always copies to the clipboard, and the plugin additionally saves the image in the folder. Depending on its settings, Windows 11 also stores a copy of its own.
- With HDR, colors in the screenshot may look paler.

## Languages
The same as OpenDeck itself: English, German, Korean, Portuguese (Brazil), Swedish, Ukrainian (fallback: English).

## Installation
The dial uses its own display layout and therefore needs OpenDeck 2.14 or later (devices from device plugins, e.g. Ajazz), or 2.13 or later for the Stream Deck +.

1. Download `SwissDeck-vX.Y.Z.zip` from the [releases](https://github.com/CaptainCookLP/opendeck/releases?q=essentials) (test builds: Actions → *SwissDeck CI* → Artifacts).
2. OpenDeck → Plugins → *Install from file*.
3. Drag an action from the **SwissDeck** category onto a key. **Volume** also works on a dial.

## Building
```bash
cargo test
cargo build --release   # essentials.exe
```
The folder `io.github.captaincooklp.swissdeck.sdPlugin` plus `essentials.exe` makes up the plugin. On Linux, the project builds and runs its tests with a stand-in for Windows (`src/platform/fake.rs`).

## Status
Alpha, tested on Windows with OpenDeck. On Windows, the CI checks a real media session, screenshots, and opening and closing a program, and running a PowerShell script. It can't check volume and microphone because there are no audio devices there.

## CI & releases
- **CI** (`essentials-ci.yml`): plugin structure, `cargo fmt`/`clippy`, tests on Linux and Windows, Windows build as a ZIP artifact.
- **Release** (`essentials-release.yml`): Actions → *SwissDeck Release* → *Run workflow* on `main` with a version, or push a matching tag `essentials-vX.Y.Z`.
- Check locally (in the `essentials/` folder): `python3 scripts/validate_plugin.py && cargo test`.

The entry for the OpenAction catalogue is in `docs/openaction-catalogue-entry.json`.
