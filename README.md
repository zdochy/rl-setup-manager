# RL Setup Manager

A Windows app to save and apply your settings for Rocket League in one click:
camera, keyboard & mouse, controller and video, alone or mixed together.

![Home screen](docs/screens/home.png)

## Download
Get the installer from the [Releases page](https://github.com/zdochy/rl-setup-manager/releases). Windows 10 or 11.

The installer is not signed (a certificate costs money every year), so Windows SmartScreen may warn you.
You can compare the file with `SHA256SUMS.txt` on the release: `Get-FileHash .\the-installer.exe` in PowerShell.

Tested on Epic. **On Steam? I need testers:** fill in the [feedback form](https://github.com/zdochy/rl-setup-manager/issues/new?template=feedback.yml)
and say what works and what does not. Never post your save files, their names can identify your account.

## What it does
- **Presets by category.** Save your current settings, then apply a preset or mix categories freely
  (one preset's camera with another's bindings). Every apply shows exactly what will change first.
- **Pro presets.** Camera settings of about 3,000 pro players, read from Liquipedia, with the date of each value.
  Copy a pro's camera on top of your own settings. Controller values are shown for reference only.
- **Share codes.** Turn a preset into a short text code and paste it on another PC. No account, no server.
  An imported code becomes a normal preset file; it is never applied directly.
- **Key warning.** If a change replaces keys or buttons you set, the app lists them and asks you to check first.
- **Bindings.** A read-only drawing of your controller (Xbox, PlayStation, Switch, GameSir Tarantula or GameSir Royale 2) and a 60 % keyboard
  (QWERTY or AZERTY) with what each button does.
- **Backups.** A backup before every change. A restore shows what goes back and asks you to confirm.

| | |
|---|---|
| ![Presets](docs/screens/presets.png) | ![Before you apply](docs/screens/apply.png) |
| ![Pro presets](docs/screens/pros.png) | ![Controller bindings](docs/screens/bindings-controller.png) |
| ![Keyboard bindings](docs/screens/bindings-keyboard.png) | ![Share codes](docs/screens/share.png) |
| ![Backups](docs/screens/backups.png) | |

Screens of the app with sample accounts and presets.

## How it stays safe
- It never writes while the game is running (it asks you to close it first). No injection, no memory reading, no mods.
- It only reads and writes inside your Documents folder (`My Games\Rocket League` and `RL Setup Manager`).
  It never opens the game's install folder or the game itself.
- Every write is backed up first, written to a temporary file, swapped in atomically, re-read and verified, and rolled back on failure.
- If the game version or the save-file format is unknown, it changes nothing and tells you.
- Share codes and presets are untrusted input: size-limited, checked field by field, values clamped, never executed.
- The app makes no network calls and has no telemetry. Fonts are bundled. A link (for example to a Liquipedia page)
  opens in your browser only when you click it, and any site other than Liquipedia asks first.

## Build
Requires Node 22 and Rust (stable).

```bash
npm install
npm run check          # types
npm run lint:tokens    # no hard-coded colors
npm run test:scripts
cd src-tauri && cargo test
npm run tauri dev      # needs a desktop
```

Release installers are built only by GitHub Actions. `scripts/capture-app.mjs` retakes the screenshots above.

## License
GPL-3.0, see [LICENSE](LICENSE). Pro player data comes from [Liquipedia](https://liquipedia.net/rocketleague/)
under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/), and the data file `data/pros.json` is shared under the same license.
The bundled font is IBM Plex Sans, under the [SIL Open Font License](static/licenses/IBM-Plex-Sans-OFL.txt).

Not affiliated with or endorsed by Psyonix or Epic Games. Rocket League is a trademark of its owners.
