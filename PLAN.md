# Plan

Status: `done` · `now` · `next` · `later`

| Phase | Content | Status |
|---|---|---|
| 1a | Skeleton: Tauri + SvelteKit, .gitignore, CI build, Dependabot | done |
| 1b | DESIGN.md, tokens, mockups (8 screens + controller sheet). v3 approved | done |
| 1c | App shell: theme tokens, base components, navigation, all screens as routes | done |
| 1d | Liquipedia import script + first full run (3040 players) | done |
| 0 | On a real PC, game closed: full backup of settings files, map every setting | done (open items in docs/settings-map.md) |
| 2 | Video + keyboard/mouse: no ini files needed, it is all in the save file (phase 3) | merged into 3 |
| 3 | Save-file reader/writer (camera, controls, bindings, video), tested on copies and live | done |
| 3b | Tauri command layer (`src-tauri/src/api.rs`) + screens: My presets (save, preview, apply) and Backups (preview, restore) connected, tested in the real window | done |
| 3c | Mix categories: categories, partial presets, preview_mix / apply_mix, binding diffs, audit | done |
| 4 | Bindings screen (read only: detailed pad drawings for 5 pads, 60 % keyboard, AZERTY switch) | done |
| 5 | Pro presets screen: list, player page, copy camera to a preset (controller copy later) | checked live (.limbo, Copy camera, link confirm) |
| 5b | Share codes (export, import as a preset file) | checked live (copy, check, save as preset) |
| 5d | Account picker (choose the account, last use, refused account greyed), account names, presets and backups tell their account | done |
| 5c | Featured: a curated list from the GitHub catalog (page kept, hidden in the sidebar) | later: curated list |
| 6 | Bug hunt: damaged files, trapped codes, locked/read-only files, two accounts, long paths (tests in `api.rs`) | done (real full disk and OneDrive lock not tested live) |
| 4b | New look: gold accent, snake logo and artwork, Home cards, snake pieces on every page | done, approved 2026-12-28 (reference in `design/shots/`) |
| 6b | Warning before keys the player set are replaced; players sharing a nickname told apart | done |
| 6c | Restore works when the game removed, added or damaged files since the backup | done, checked on real files: identical after the restore |
| 6d | Accounts where a second local player has joined (two profiles in the save): only the main one is read and written | done (checked on copies of real saves) |
| 7 | Release: version 1.0.0, app screenshots, installer built by Actions with checksums, draft release on a tag | done: 1.0.0 and 1.0.1 published 2026-12-28 |
| 7b | Feedback form for testers, linked from the README | done |
| 8a | Steam: review detection, writing, backup and restore on test files before inviting testers | next (first) |
| 8b | Steam: one or two testers on a real PC, results through the feedback form | next, after 8a. NOT TESTED on a real Steam account |
| 8c | On a real PC: isolate the settings still uncertain in docs/settings-map.md (three transitions and the camera checkboxes first) | next. NOT TESTED |
| 8d | TypeScript 7 (PR 6): the check fails until the Svelte content mapper is installed and set in tsconfig.json | next, not urgent |

## Decisions
- Front: SvelteKit (static SPA) + Svelte 5 — light, compiles away, good Tauri support.
- Fonts bundled locally (Fontsource), never loaded from a CDN: rule 5 (no network).
- Commit email: GitHub noreply address, so the personal email never shows in the public history.
- Installer targets: NSIS + MSI, Windows only.
- Game state `unknown` (process list unreadable) blocks writes like `running`: fail closed.
- Share-code alphabet: Crockford Base32 (no 0/O, 1/I/L confusion) — readable in any font.
- Pro data from the MediaWiki API (`action=query`, wikitext of player pages), never `action=parse` or HTML.
  A 429 stops the run at once (repeated 429s can lead to an IP ban); only 5xx are retried.
