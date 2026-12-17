# Build and publish Cloud Radio

[Back to the README](../README.md) · [Инструкция на русском](BUILD.md)

## Build on Windows

1. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**, the x64 MSVC tools, and a Windows SDK.
2. Install [Rustup](https://rustup.rs/) for x64 MSVC and the [.NET 8 SDK for x64](https://dotnet.microsoft.com/download/dotnet/8.0). Rustup uses the pinned toolchain in `asi/rust-toolchain.toml`. [Node.js](https://nodejs.org/) 22 or later runs the player tests. The build skips those tests if Node.js is unavailable.
3. From the repository root, run:

   ```powershell
   .\Build.cmd
   ```

   The first build needs internet access to download the toolchain and dependencies. If you already have a `dist` folder, move it elsewhere before rebuilding.
4. After **Build complete**, use the `dist` folder for [installation](../README.md#installation). It contains the ASI, the self-contained Windows player, the configuration and a `SHA256SUMS.txt` manifest. The player still requires the WebView2 Runtime.

The build runs the regular Rust tests. Tests that require a physical DualSense or a local game image are intentionally ignored by default. If the build stops, check the first error before using its output.

## Build with GitHub Actions

1. Open **Actions → Build Cloud Radio → Run workflow** on GitHub. The workflow file must be present on the default branch.
2. Once the run succeeds, download **CloudRadio-win-x64** from the run's **Artifacts** section.
3. To distribute the build publicly, create a draft release under **Releases**, choose a tag such as `v0.1.4`, and attach the Windows ZIP. Include the supported game build, what changed, and what you tested.

The workflow runs manually and retains its artifact for seven days. It does not create a release. [GitHub's manual workflow guide](https://docs.github.com/actions/managing-workflow-runs/manually-running-a-workflow).

Before publishing, check playback in Cloud Player and in the game. Also test Page Down and Page Up, switching away from the station, and the icon or cover art.

## Custom station icon

Start with a square PNG. If Python and Pillow are installed, convert `my-icon.png` to the required raw format:

```powershell
py -c "from PIL import Image; from pathlib import Path; img=Image.open('my-icon.png').convert('RGBA').resize((256,256), Image.Resampling.LANCZOS); Path('cloud_rgba.bin').write_bytes(img.tobytes())"
```

Check that `cloud_rgba.bin` is exactly **262,144 bytes**. Copy it next to the ASI and enable `custom_icon`. To keep the icon visible instead of showing cover art, disable `album_art`. Restart the game to apply changes. Remove `cloud_rgba.bin` to restore the bundled icon.

## Project layout

| Path | Purpose |
| --- | --- |
| `asi/src/lib.rs`, `setup.rs` | Detect the game build and set up the station. |
| `asi/src/link.rs`, `pad.rs` | Start the player and forward keyboard and controller commands. |
| `asi/src/beat.rs`, `inject.rs` | Capture the WebView2 process audio via WASAPI and route it into the game mixer. |
| `asi/src/icon.rs`, `art.rs` | Station icon and cover art. |
| `player/Program.cs`, `player/www/` | Windows player, notification-area icon, SoundCloud widget, and local profile. |
| `tests/player.cjs` | Offline tests with a simulated widget. |

Run the player tests from the repository root with:

```bash
node --test tests/player.cjs
```
