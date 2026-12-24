# VoiceDial

*The plugin has a new ID since v0.2.0, so OpenDeck treats it as a new plugin: add its actions to your keys again, then remove the old version.*

OpenDeck plugin for Windows and Linux: keys show who is in your Discord voice chat, and a dial controls how loud each person is for you. There is also a key for your own microphone.

![VoiceDial: keys, dial display and settings](docs/vorschau.png)

## Actions
- **Microphone** (key): mutes your microphone in Discord, green is on, red is muted. It can also stay on only while you hold the key.
- **Person** (key): shows the person in one place of the voice chat, with name, avatar and volume. New keys get the next free place by themselves, you can change it with *Index*. Press the key to select the person for the dial.
- **Person volume** (dial): turn to change the volume of the selected person from 0 to 200%, press to mute them or go back to 100%.

On the Person key, a green ring means speaking, a blue frame means selected, a red speaker means muted by you and a crossed-out microphone means the person has muted themselves. You yourself are not listed.

Volume and mute only apply to you, everyone else hears the person as before. By default, places follow the order in which people join, for those already there the order Discord reports. You can also sort by name. When someone leaves, the others move up.

## Connecting to Discord
You need your own Discord application, which is free. You only do this once for all keys:

1. Open the [Discord Developer Portal](https://discord.com/developers/applications) and create an application. The name doesn't matter.
2. Under *OAuth2*, add the redirect `http://localhost` and save.
3. Copy the client ID and client secret into the settings of any VoiceDial action and click **Connect**.
4. Confirm the request in the Discord window.

The reason: Discord only lets applications control voice chat for other people [after a review](https://docs.discord.com/developers/topics/rpc). Until then, an application works for its owner and up to 50 invited testers.

## Good to know
- The Discord desktop app must be running. Discord in the browser doesn't offer the interface.
- Discord allows only one program at a time to change voice settings. A second Discord plugin or a similar tool can get in the way.
- According to Discord, voice settings go back to their previous state when the program that changed them disconnects, for example when you close OpenDeck.
- *Microphone* in [SwissDeck](../essentials/README.md) mutes the microphone for all programs in Windows instead. The two are independent.

## Network and storage
- The plugin talks to the Discord app on your computer. It only uses the internet to sign in (`discord.com`) and for avatars (`cdn.discordapp.com`).
- OpenDeck stores the client ID, client secret and access tokens unencrypted in its configuration folder. To revoke access, remove your application under *Authorized Apps* in Discord's settings.
- The plugin requests the permissions `rpc`, `identify`, `rpc.voice.read` and `rpc.voice.write`. It can't read messages.

## Languages
The same as OpenDeck itself: English, German, Korean, Portuguese (Brazil), Swedish, Ukrainian (fallback: English).

## Installation
1. Download `VoiceDial-vX.Y.Z.zip` from the [releases](https://github.com/CaptainCookLP/opendeck/releases?q=voicedial) (test builds: Actions → *VoiceDial CI* → Artifacts).
2. OpenDeck → Plugins → *Install from file*.
3. Drag the actions (category VoiceDial) onto keys and a dial, then connect to Discord as described above.

## Development
```bash
cargo test
cargo build --release
python3 scripts/validate_plugin.py
```
Releases: start Actions → *VoiceDial Release* on `main` with a version number, see the [main README](../README.md#publishing-a-release).

The entry for the OpenAction catalogue is in `docs/openaction-catalogue-entry.json`.

## Status
Alpha. Tested with OpenDeck and the real Discord app, and automatically against a simulated OpenDeck and a simulated Discord.

*Note: This plugin was developed with the help of AI (Claude) and is not affiliated with Discord.*
