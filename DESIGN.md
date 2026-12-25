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
| `--line-soft` | `#1E242C` | Row separators inside panels |
| `--line` | `#28303B` | Panel borders (1 px) |
| `--line-strong` | `#3A4452` | Focused or selected borders |
| `--text` | `#E6EAF0` | Main text, values |
| `--text-dim` | `#97A1AF` | Labels, secondary text |
| `--text-faint` | `#646E7C` | Hints, units, disabled |
| `--blue` | `#7FA6D6` | Muted. Only marks what will change (diff values, changed bindings) |
| `--orange` | `#EE8636` | Featured marker only (section title). Never for actions or backgrounds. |
| `--ok` | `#3FB07F` | Game closed, file verified, apply done |
| `--danger` | `#E5534B` | Game running, failed check, destructive actions |
| `--warn` | `#D9AE4A` | Value clamped, unknown version (blocks writes) |

Dosage: the UI is grayscale. Blue only on changed values, orange only on the Featured title. Selection = `--panel-raised`. Orange never sits next to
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
- **Primary button**: `--text` fill, `--bg` text, chamfer, Barlow Condensed uppercase. One per screen.
- **Secondary button**: transparent, 1 px `--line-strong` border, `--text`.
- **Danger button**: transparent, `--danger` text and border; filled only inside a confirm dialog.
- **Panel**: `--panel`, 1 px border, title in Barlow Condensed 13 px `--text-dim` uppercase.
- **Value row**: label left (`--text-dim`), value right (`--text`, tabular). Diff shows `old → new`, new value in `--blue`.
- **Category chips**: Camera, Keyboard & mouse, Controller, Video. Outline icon + label, `--panel-raised` when included.
- **Status** (top bar only): 8 px dot + plain text. Game closed = `--ok`, running = `--danger`, unknown version = `--warn`.
  Elsewhere a blocked action is explained in plain text next to the disabled button. No colored banners.
- **Labels** (Pro, Auto, Manual...): plain uppercase text in `--text-faint`, no background, no color.
- **Icons**: our own, 20 px grid, 1.5 px stroke, square caps. No icon fonts, no emojis.
- **Controller drawing**: our own flat outline, width:height about 1.5:1, never scaled unevenly (SVG drawn at 1:1, max width).
  Layouts: Xbox, PlayStation, Switch (same silhouette, our own button glyphs, no brand marks).
  Leader lines 1 px `--line-strong`, horizontal with at most one bend, never crossing. Label = action, then key in `--text-faint`.
- **Keyboard drawing**: 60 % layout + mouse, keycaps 40 px, bound keys show the action under the legend; unbound keys faint.
  QWERTY / AZERTY switch.

## Motion
- 120 ms ease-out for hover and press, 180 ms for panels and dialogs. No bounce, no parallax.
- Apply progress: a thin bar under the top bar with labeled steps (Backup, Write, Verify).
- Respect `prefers-reduced-motion`: no transitions.

## Feedback from Matthias (Retours de Matthias)
(dated, newest first)
- 2026-12-25 · after the fixes (voice)
  - App is "rather clean". Priority now: bugs first, looks last.
  - Redraw the pads with a real PlayStation look for PlayStation and a Switch look for Switch (Xbox is close already).
  - Share & import: do not show the huge code. Only a Copy button that copies it.
  - Pro presets: add a quick pick of the most chosen players (Zen, Atto, Firstkiller...), search stays.
  - Look: sober and clean, no colour or at most one small colour, never blue.
  - At the very end: make it more attractive (nicer preset cards, Home, Share, Bindings), still sober; check design skills.
- 2026-12-25 · real-window tour (account 4)
  - Account picker mockup validated; the app must never pick an account silently.
  - Home, Bindings, Share and Pro presets match his game; the controller binds he checked are right.
  - Restore keeps its 2 steps but with clearer buttons. Empty binds read "Unbound". Show his own deadzone and sensitivity. Known defaults show the number.
  - PlayStation drawing "does not have the right look"; back paddles are not drawn (his pad has paddles and macros). To redo.
  - Says the work so far is clean; more feedback to come once everything is finished.
- 2026-12-21 · v3 approved
  - Grayscale version approved as the base for the real UI.
- 2026-12-21 · v2 review
  - Too much blue, not pretty. More sober, cleaner. → UI goes grayscale, light primary button, softer row lines.
- 2026-12-21 · v1 review
  - Overall look: OK, clean. Keep the dark base, fonts and layout.
  - Controllers: ugly, look stretched. Redraw with real proportions.
  - Colored banners and badges ("The game is running", PRO, FEATURED, blue/red/yellow tags) look AI-made and odd. Go more neutral.
  - Keyboard players need the same treatment: add a clean keyboard + mouse view.

## Avoid
- Purple or generic gradients, glassmorphism, glow, neon.
- Emojis, icon fonts, any brand logo or official controller art.
- Grids of identical cards; colored left borders on cards.
- Empty marketing text ("Elevate your game"). Every label says what it does.
- Orange used as a button color, or blue and orange side by side.
- Colored badges, tinted banners, colored borders on boxes for status. Status = small dot + plain text.
- Rounded "pill" buttons and large radii.
