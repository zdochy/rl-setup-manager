# Design

## Mood
A pit-crew tool: dark, precise, dense where it matters. It should feel like serious
setup software a pro would trust, not a toy. One small gold accent is the only colour; it marks actions and what will change.

**Reference look (approved 2026-12-28):** screenshots of every page in `design/shots/` (open `index.html`). New screens must match them: gold accent, snake head logo, big snake only on Home, quiet body-only pieces elsewhere.

## Palette (tokens in `src/lib/theme/tokens.css`)
| Token | Hex | Role |
|---|---|---|
| `--bg` | `#0E1011` | Window background |
| `--panel` | `#151819` | Panels, sidebar, tables |
| `--panel-raised` | `#1D2123` | Hover rows, inputs, menus, selected nav |
| `--line-soft` | `#1C2022` | Row separators inside panels |
| `--line` | `#272C2F` | Panel borders (1 px) |
| `--line-strong` | `#3A4145` | Focused or selected borders |
| `--text` | `#E8EAEA` | Main text, values |
| `--text-dim` | `#9AA1A3` | Labels, secondary text |
| `--text-faint` | `#858E91` | Hints, units, disabled |
| `--accent` | `#F0B429` | Gold. Primary button, focus ring, values that will change. Nothing else. |
| `--ok` | `#3FB07F` | Game closed, file verified, apply done |
| `--danger` | `#E5534B` | Game running, failed check, destructive actions |
| `--warn` | `#E8833A` | Value clamped, unknown version (blocks writes) |

Dosage: the UI is grayscale. The accent appears on the primary button (one per screen), the focus ring and changed values. Status colors appear only as small dots, icons and text.

## Fonts (bundled with the app, never from a CDN)
- **IBM Plex Sans** 400/500/600 for everything, sentence case, no letter-spacing. Numbers in tabular figures (`font-variant-numeric: tabular-nums`).
- Sizes: 12 / 13 (base) / 15 / 20 / 28 / 40 px. Line height 1.45 for text, 1.1 for titles.

## Shapes
- Radius 6 px on controls, 10 px on panels and dialogs. No chamfers, no pills.
- Borders 1 px `--line`. No drop shadows except menus and dialogs (`0 8px 24px #000a`).
- Spacing grid 4 px; panel padding 16 or 20 px.

## Components
- **Primary button**: `--accent` fill, dark text, 6 px radius. One per screen.
- **Secondary button**: transparent, 1 px `--line-strong` border, `--text`.
- **Danger button**: transparent, `--danger` text and border; filled only inside a confirm dialog.
- **Panel**: `--panel`, 1 px border, 10 px radius, title in Plex Sans 13 px 600 `--text-dim`.
- **Value row**: label left (`--text-dim`), value right (`--text`, tabular). Diff shows `old → new`, new value in `--accent`.
- **Category chips**: Camera, Keyboard & mouse, Controller, Video. Outline icon + label, `--panel-raised` when included.
- **Status** (top bar only): 8 px dot + plain text. Game closed = `--ok`, running = `--danger`, unknown version = `--warn`.
  Elsewhere a blocked action is explained in plain text next to the disabled button. No colored banners.
- **Labels** (Pro, Auto, Manual...): plain uppercase text in `--text-faint`, no background, no color.
- **Icons**: our own, 20 px grid, 1.5 px stroke, square caps. No icon fonts, no emojis.
- **Controller drawing**: our own detailed SVG artwork in `static/pads/` (448 x 356, never scaled unevenly), each pad in its own colours (the only place colours are not tokens). Leader lines and labels are drawn over it by `src/lib/pads.ts`; a bound button gets an accent ring. Back paddles are drawn but have no binding.
  Layouts: Xbox, PlayStation, Switch (same silhouette, our own button glyphs, no brand marks).
  Leader lines 1 px `--line-strong`, horizontal with at most one bend, never crossing. Label = action, then key in `--text-faint`.
- **Keyboard drawing**: 60 % layout + mouse, keys 40 px wide and 52 px tall. Bound keys show a short name on one or two lines (`SHORT` in `src/lib/pads.ts`), `+1` when a key does more; the full names are listed under the drawing. Unbound keys faint.
  QWERTY / AZERTY switch.

## Motion
- 120 ms ease-out for hover and press, 180 ms for panels and dialogs. No bounce, no parallax.
- Apply progress: a thin bar under the top bar with labeled steps (Backup, Write, Verify).
- Respect `prefers-reduced-motion`: no transitions.

## Avoid
- Purple or generic gradients, glassmorphism, glow, neon.
- Emojis, icon fonts, any brand logo or official controller art.
- Grids of identical cards; colored left borders on cards.
- Empty marketing text ("Elevate your game"). Every label says what it does.
- A second accent colour.
- Colored badges, tinted banners, colored borders on boxes for status. Status = small dot + plain text.
- Rounded "pill" buttons and large radii.
