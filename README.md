**English** · [Русский](RU_README.md)

![Cloud Radio. SoundCloud radio for GTA VI](docs/banner-en.png)

# Cloud Radio

**Version 0.1.4 · Windows 11 x64 · MIT**

Cloud Radio adds a **SoundCloud** station to the GTA VI radio wheel. Choose a track or playlist once, then listen through the in-game radio and skip tracks with your keyboard or controller.

[Install](#installation) · [Choose music](#choose-your-music) · [Controls](#controls) · [Settings](#settings) · [Build](docs/BUILD.en.md) · [Troubleshooting](docs/TROUBLESHOOTING.en.md)

## Features

- Play public SoundCloud tracks and playlists. For private playlists, use a secret share link or the official embed code.
- See the track title, artist and cover art on the radio wheel when the SoundCloud widget provides them.
- Load your saved playlist when GTA VI starts. Playback pauses when the in-game radio stops playing the station.
- Run Cloud Player in the Windows notification area. It uses Microsoft Edge WebView2, so there is no need to launch a separate browser or Spotify.

> [!NOTE]
> Cloud Radio is an experimental single-player mod for **Xbox Series build 1.0.2.1** running on PC with a compatible ASI loader. Audio playback was confirmed on an earlier version under VODKA 0.7.7. Version 0.1.3 built successfully on Windows. The keyboard shortcuts and cover art in 0.1.4 still need in-game testing.

## Installation

You need **Windows 11 x64**, a compatible ASI loader and the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

1. Download a Windows package from [Releases](https://github.com/imkyku/gta-vi-soundcloud-radio/releases) if one is available. If you have the source code, follow the [build guide](docs/BUILD.en.md) to create the `dist` folder.
2. Close the game and Cloud Player. If the original Spotify Radio mod is installed as `vi_radio.asi` or `vi_radio.dll`, move its files out of every mod directory the loader scans. Both mods use the same station slot.
3. In VODKA, go to **Mods → Native mods → Open folder**. The default path is `%LOCALAPPDATA%\VODKA\mods`. For Larp or VISE, use the directory your loader scans for ASI files.
4. Copy `soundcloud_radio.asi`, `soundcloud_radio.toml`, and the **entire** `CloudPlayer` folder into that directory. In VODKA, enable **Native mods** and click **Refresh**.

```text
mods/
├── soundcloud_radio.asi
├── soundcloud_radio.toml
└── CloudPlayer/
    ├── CloudPlayer.exe
    └── www/
```

Keep all the other Windows build files inside `CloudPlayer` as well.

## Choose your music

1. With the game closed, open `CloudPlayer\CloudPlayer.exe`.
2. Paste a SoundCloud link or embed code, click **Open** (`Открыть`), and press ▶ in the widget to check playback.
3. Close the preview window, launch GTA VI, and select **SoundCloud** on the radio wheel.

### Public tracks and playlists

Use a full URL such as `https://soundcloud.com/artist/track` or `https://soundcloud.com/artist/sets/playlist`. For a short `on.soundcloud.com` link, open it and copy the full URL from the browser.

### Private playlists

On SoundCloud, open your playlist and select **Share → Embed**. Check that the preview plays, then copy the entire embed code and paste it into Cloud Player. You can also paste the full secret link from **Share**. The SoundCloud widget handles playback permissions. Cloud Player does not require you to sign in.

Treat secret links like access keys. Cloud Player saves the link in its local WebView2 profile at `%LOCALAPPDATA%\CloudRadio\Profile`. To change playlists, double-click the tray icon and paste a new link. To reset the player, close the game and Cloud Player, then move the `Profile` folder elsewhere. Keep that folder and secret links out of public uploads and bug reports.

## Controls

| Device | Next track | Previous track |
| --- | --- | --- |
| Keyboard | **Page Down** | **Page Up** |
| Xbox / XInput | Hold **D-pad Left** and press **B** | Hold **D-pad Left** and press **X** |
| DualSense | Hold **D-pad Left** and press **Circle** | Hold **D-pad Left** and press **Square** |

Keyboard shortcuts work when the game window is active and your own radio is tuned to SoundCloud. The radio wheel can stay closed. If you load a single track, either skip button restarts it. Keyboard and controller shortcuts can be disabled independently.

## Settings

Edit [`soundcloud_radio.toml`](soundcloud_radio.toml) next to the installed ASI, then restart the game.

| Key | Default | Effect |
| --- | --- | --- |
| `volume_db` | `-5` | SoundCloud station gain, from `-25` to `+3` dB. |
| `keyboard_skip` | `true` | Page Down and Page Up track controls. Set to `false` if they conflict with your key bindings. |
| `controller_skip` | `true` | Controller track controls. Keyboard-only players can set this to `false`. |
| `album_art` | `true` | Show available cover art. Set to `false` to use the station icon throughout. |
| `custom_icon` | `true` | Enable the custom station icon and cover art. Set to `false` to use the built-in game icon. |
| `beat_tracking` | `false` | Analyze the beat for character animations. |
| `world_radios` | `false` | Also play through other in-world radios that are already tuned to the station. This does not turn them on or retune them. |

### Adjust the volume

Compare SoundCloud with a stock station in the same car. Start at `-5`. Try `-8` if SoundCloud is louder, or `-2` if it is quieter. This setting changes the gain for the whole station. Individual tracks can still differ in loudness.

### Use a fixed icon

Set `album_art = false` and leave `custom_icon = true`. To supply your own icon, place `cloud_rgba.bin` next to the ASI. It must contain **256 × 256 raw RGBA8 pixels** (**262,144 bytes**, with no header). [Convert a PNG](docs/BUILD.en.md#custom-station-icon).

## Update or uninstall

- **Update:** with the game closed, replace the ASI and `CloudPlayer` folder with files from the same package. You can keep your `soundcloud_radio.toml` and saved playlist.
- **Uninstall:** with the game closed, remove `soundcloud_radio.asi`, `soundcloud_radio.toml`, and `CloudPlayer` from the mods folder. You can remove the player profile and log separately.

## Build and support

- [Build on Windows, run GitHub Actions, and package a release](docs/BUILD.en.md)
- [Troubleshoot audio, artwork, shortcuts, and input lag](docs/TROUBLESHOOTING.en.md)
- [Changelog (Russian)](CHANGELOG.md)

## License

[MIT](LICENSE). Based on [GTA VI Spotify Radio v0.3.2](https://github.com/c4k3ss/GTA-VI-Spotify-Radio/tree/59c79203791330a388bffd995239c33d7457f0af) by c4k3ss. The custom icon slot is adapted from [v0.3.3-rc.2](https://github.com/c4k3ss/GTA-VI-Spotify-Radio/tree/v0.3.3-rc.2).

Cloud Radio is an independent mod. This repository contains the mod and player source code, including the custom station icon. It does not include game files, a loader, or music recordings.
