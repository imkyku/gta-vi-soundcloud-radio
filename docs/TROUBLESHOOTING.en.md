# Troubleshooting

[Install and configure](../README.md) · [Build guide](BUILD.en.md) · [Диагностика на русском](TROUBLESHOOTING.md)

| Symptom | What to check |
| --- | --- |
| The station is missing | In VODKA, enable **Native mods**. Put the ASI directly in the mods directory and restart the game. Look for `soundcloud_radio.log` next to the ASI. |
| The log says `unsupported game build` | Check the game image version. Cloud Radio targets Xbox Series build 1.0.2.1. The VODKA launcher version is separate. |
| The log says `Missing CloudPlayer` | Copy the entire `CloudPlayer` directory next to the ASI. |
| Cloud Player won't open | Check that the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) is installed. Close the preview window before starting the game. |
| A private playlist won't play | Check the preview under **Share → Embed** on SoundCloud. If it plays, paste a fresh copy of the complete embed code. A reset secret link no longer grants access. |
| The player works separately, but the game is silent | Select SoundCloud and look for `player: arm`, `player: live`, or `beat: capture error` in the mod log. Check that the player is not muted in the Windows volume mixer. |
| Cover art is missing | Check `custom_icon = true` and `album_art = true`. Look for `icon: published texture` and `icon: cover -> texture` in the log. Try `custom_icon = false` to use the stock game icon. |
| Page Up / Page Down do nothing | Check that your ASI is v0.1.4 or newer, `keyboard_skip = true`, the game window has focus, and your own radio is tuned to SoundCloud. Test with a playlist that has multiple tracks. |
| SoundCloud is too loud or too quiet | Adjust `volume_db` and restart the game. Cloud Radio lowers the player session in the Windows mixer while routing it to the game. Leave that mixer level alone during playback. |

## Stutters or input lag

1. Leave `beat_tracking = false`. Compare the same stretch of road with the mod enabled and disabled, keeping the VODKA settings the same.
2. If the change is noticeable with the mod enabled, try `album_art = false`. If it persists, try `custom_icon = false`. Change one setting at a time and restart the game.
3. If the problem persists with the mod disabled, compare the same location with frame generation on and off. VODKA's log can show frame intervals, while the comparison helps identify changes in how the controls feel.

## Report a problem

Include the Cloud Radio version, the loader and its version, the game build, and the steps to reproduce the issue. Attach a short excerpt from `soundcloud_radio.log` next to the ASI. For performance issues, include the matching lines from VODKA's log. Remove secret links, embed codes containing tokens, account details, and personal paths. If a private track is involved, try reproducing the issue with a public playlist first.
