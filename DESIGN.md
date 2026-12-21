# Design

## Mood
A pit-crew tool: dark, precise, dense where it matters. It should feel like serious
setup software a pro would trust, not a toy. Team blue and orange are signals, not decoration.

## Palette (tokens in `src/lib/theme/tokens.css`)
| Token | Hex | Role |
|---|---|---|
| `--bg` | `#0D1015` | Window background |
| `--panel` | `#151A21` | Panels, sidebar, tables |
| `--panel-raised` | `#1C222B` | Hover rows, inputs, menus |
| `--line` | `#28303B` | Borders and dividers (1 px) |
| `--line-strong` | `#3A4452` | Focused or selected borders |
| `--text` | `#E6EAF0` | Main text, values |
| `--text-dim` | `#97A1AF` | Labels, secondary text |
| `--text-faint` | `#646E7C` | Hints, units, disabled |
| `--blue` | `#3D8BEB` | Primary action, selection, "your" presets |
| `--blue-soft` | `#3D8BEB` at 14 % | Selected row / chip background |
| `--orange` | `#EE8636` | Pro and featured content, highlights. Never for actions. |
| `--orange-soft` | `#EE8636` at 14 % | Featured background |
| `--ok` | `#3FB07F` | Game closed, file verified, apply done |
| `--danger` | `#E5534B` | Game running, failed check, destructive actions |
| `--warn` | `#D9AE4A` | Value clamped, unknown version (blocks writes) |

Dosage: blue and orange together take less than 10 % of any screen. Orange never sits next to
blue on the same control. Status colors appear only as small dots, icons and text.

## Fonts (bundled with the app, never from a CDN)
- **Barlow Condensed** 600, uppercase, letter-spacing 0.04em: screen titles, section labels, buttons, big numbers.
- **IBM Plex Sans** 400/500/600: everything else. Numbers in tabular figures (`font-variant-numeric: tabular-nums`).
- Sizes: 12 / 13 (base) / 15 / 20 / 28 / 40 px. Line height 1.45 for text, 1.1 for titles.

## Shapes
- Radius 2 px on everything (inputs, panels, chips). Near-square, firm edges.
- Signature: **45° chamfer** (8 px) on the top-right corner of primary buttons and the active nav marker. Only there.
- Borders 1 px `--line`. No drop shadows except menus and dialogs (`0 8px 24px #000a`).
- Spacing grid 4 px; panel padding 16 or 20 px.

## Components
- **Primary button**: `--blue` fill, `--bg` text, chamfer, Barlow Condensed uppercase. One per screen.
- **Secondary button**: transparent, 1 px `--line-strong` border, `--text`.
- **Danger button**: transparent, `--danger` text and border; filled only inside a confirm dialog.
- **Panel**: `--panel`, 1 px border, title in Barlow Condensed 13 px `--text-dim` uppercase.
- **Value row**: label left (`--text-dim`), value right (`--text`, tabular). Diff shows `old → new`, new value in `--blue`.
- **Category chips**: Camera, Keyboard & mouse, Controller, Video. Outline icon + label, filled `--blue-soft` when included.
- **Status pill** (top bar): dot + text. Game closed = `--ok`, running = `--danger`, unknown version = `--warn`.
- **Icons**: our own, 20 px grid, 1.5 px stroke, square caps. No icon fonts, no emojis.
- **Controller drawing**: our own flat outline, `--line-strong` stroke on `--panel-raised`; mapped buttons in `--text`, callout lines 1 px `--line-strong`.

## Motion
- 120 ms ease-out for hover and press, 180 ms for panels and dialogs. No bounce, no parallax.
- Apply progress: a thin bar under the top bar with labeled steps (Backup, Write, Verify).
- Respect `prefers-reduced-motion`: no transitions.

## Feedback from Matthias
(dated, newest first)
- _Nothing yet: mockups v1 sent 2026-12-21._

## Avoid
- Purple or generic gradients, glassmorphism, glow, neon.
- Emojis, icon fonts, any brand logo or official controller art.
- Grids of identical cards; colored left borders on cards.
- Empty marketing text ("Elevate your game"). Every label says what it does.
- Orange used as a button color, or blue and orange side by side.
- Rounded "pill" buttons and large radii.
