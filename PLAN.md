# Plan

Status: `done` · `now` · `next` · `later`

| Phase | Content | Status |
|---|---|---|
| 1a | Skeleton: Tauri + SvelteKit, .gitignore, memory files, CI build, Dependabot | done |
| 1b | DESIGN.md, tokens, mockups (8 screens + controller sheet). v3 approved | done |
| 1c | App shell: theme tokens, base components, navigation, all screens as routes | done |
| 1d | Liquipedia import script. Tested on 3 players; full run waits for OK | now |
| 0 | On Matthias's PC, game closed: full backup of settings files, map every setting | later |
| 2 | Video + keyboard/mouse (ini files) | later |
| 3 | Camera + controller (save-file decoder, tested on copies first) | later |
| 4 | Controller visual (vendor detection: Xbox / PlayStation / Switch) | later |
| 5 | Catalog (pros, featured) + share codes | later |
| 6 | Bug hunt: security review, damaged files, trapped codes, game running | later |
| 7 | Release (signed build from Actions, README, screenshots) | later |

## Decisions
- Front: SvelteKit (static SPA) + Svelte 5 — light, compiles away, good Tauri support.
- Fonts bundled locally (Fontsource), never loaded from a CDN: rule 5 (no network).
- Commit email: GitHub noreply address, so the personal email never shows in the public history.
- Installer targets: NSIS + MSI, Windows only.
- Game state `unknown` (process list unreadable) blocks writes like `running`: fail closed.
- Share-code alphabet: Crockford Base32 (no 0/O, 1/I/L confusion) — readable in any font.
- Pro data from the MediaWiki API (`action=query`, wikitext of player pages), never `action=parse` or HTML.
  A 429 stops the run at once (repeated 429s can lead to an IP ban); only 5xx are retried.
