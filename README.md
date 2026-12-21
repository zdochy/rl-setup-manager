# RL Setup Manager

A Windows app to save and apply your settings for Rocket League in one click:
camera, keyboard & mouse, controller and video, alone or mixed together.

> Early development. Nothing is released yet. The screens below are mockups.

![Home screen mockup](design/screens/home.png)

## Planned features
- Presets by category, mixed freely (one preset's camera with another's bindings).
- Pro player settings from Liquipedia, credited, with the date each value was read.
- Share codes: copy a short text code, paste it on another PC. No account, no server.
- A drawing of your connected controller with its bindings.
- A backup before every change, restore in one click.

## How it stays safe
- It never writes while the game is running. No injection, no memory reading, no mods.
- Every write is backed up first, done atomically, re-read and verified, and rolled back on failure.
- If the game version or the save-file format is unknown, it changes nothing and tells you.
- Share codes and the pro catalog are treated as untrusted input: size-limited and checked field by field.
- Nothing leaves your PC except catalog updates from this repository. No telemetry.

## Build
Requires Node 22 and Rust (stable).

```bash
npm install
npm run tauri dev
```

Release installers are built only by GitHub Actions.

## License
GPL-3.0. Pro player data comes from [Liquipedia](https://liquipedia.net/rocketleague/) under CC BY-SA 3.0.

Not affiliated with or endorsed by Psyonix or Epic Games. Rocket League is a trademark of its owners.
