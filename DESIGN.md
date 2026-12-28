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
| `--text-faint` | `#7A8386` | Hints, units, disabled |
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
- **Keyboard drawing**: 60 % layout + mouse, keycaps 40 px, bound keys show the action under the legend; unbound keys faint.
  QWERTY / AZERTY switch.

## Motion
- 120 ms ease-out for hover and press, 180 ms for panels and dialogs. No bounce, no parallax.
- Apply progress: a thin bar under the top bar with labeled steps (Backup, Write, Verify).
- Respect `prefers-reduced-motion`: no transitions.

## Feedback from Matthias (Retours de Matthias)
(dated, newest first)
- 2026-12-28 · look (voice)
  - App still feels "too AI-made"; wants a cleaner look and many different designs to choose from.
  - First four (own invention: spec sheet, workshop, instrument, calm) rejected: "still way too AI". Wants a look based on real apps.
  - Second round, copied from real app conventions, same Home data: `design/dirs/dir-a-windows-dark`, `dir-b-windows-light` (Windows 11 Settings), `dir-c-mac` (macOS System Settings), `dir-d-desk` (classic dense desktop tool). Waiting for his pick.
  - Liked C (macOS) a bit but still "dirty, too many small things, not pleasing". Wants dark, clean, fewer items on screen, and different placements of Home / My presets / Pro presets / Current setup.
  - Third round, dark, Home cut down to 4 camera numbers + one line per category: `dir-e-linear`, `dir-f-things`, `dir-g-rail` (icon rail, big type), `dir-h-top` (top tabs, one column), `dir-i-hero`. Waiting for his pick.
  - Likes E and I, dislikes G's Current setup (too empty). Wants a bit more on screen, still neutral, plus some own artwork (characters, game feel) to make it inviting. No Rocket League art (rule 8).
  - `dir-j-hybrid`: E sidebar + I hero; hero shows our own line drawing of the camera cone (FOV, distance), cards show our own pad drawing. Waiting for his reaction.
  - J feedback: pad card good. Keyboard card must show a real keyboard drawing, Video a monitor + resolution. Camera must show real numbers, never "Default"; cleaner number style (110°). Football pitch is odd: replaced by our own side view of the camera behind a plain car shape (distance, height, angle). Needs the real game defaults for unset values (height 100 and angle -3 still unconfirmed).
  - J round 2: car and pitch drawings "ugly", removed. Wants an 80% keyboard drawing, a centered Video card, everything tidier, and a small snake as the app logo (our own drawing). He accepts 100 / -3° as the game defaults for unset camera values.
  - `dir-k-home`: snake logo and snake art in the Camera card, 110° / 270 / 100 / -3°, TKL keyboard, centered cards. Waiting for his reaction.
  - K: keyboard and video cards approved. Snake must be very detailed and clean, in the app's art direction: now `design/dirs/snake.svg`, generated by `snake-gen.mjs` (tapered body, diamond pattern, plates, clay eyes and tongue).
  - Snake v1 "not stylish enough": wants onyx black, slightly 3D look, side view, coming in from the right, very detailed. Now two snakes in side view with tube shading, scales, belly plates, clay eye and tongue (`snake-gen.mjs`). Waiting for his reaction.
  - Snakes v2 "ugly"; wants a big, real-looking black snake in real 3D, Blender allowed (not a copy of any character). Done: `design/dirs/snake-blender.py` models and renders it (onyx, diamond scales, clay eye), output `design/snake/onyx.png`, used in `dir-k-home`. Waiting for his reaction.
  - He sent a reference image: a white engraved line-art snake pack (rib contour lines on black, coiled bodies, heads with fangs). Wants that kind of visual, clean. First take: `snake-blender.py --line` renders white rib lines + outline (`design/snake/line.png`, `dir-l-home-line`). Still missing vs the reference: fangs and open mouth head, entwined snakes, scale rows. Not a copy of the pack.
- 2026-12-25 · looks (voice)
  - Do the look before the pads; more pad types later (Game Sir, Tarantula, pro pads), own shapes only.
  - Pad mockup v3 rejected ("ugly, nothing like a real pad"). Wants drawings made from photos of real pads, cleaner, with each pad in its own colours (PlayStation white and black, Tarantula orange...). Colours stay inside the drawings. Pads to cover: Xbox, PlayStation, Switch, Game Sir Tarantula, and one he called "la Royale" (name to confirm). v4 rejected too ("all smooth, not a real PlayStation"). Name pads by model (GameSir Tarantula, not "pro pad"); copy each pad's real surface details (textures, light strip, extra buttons). His own pad is an Xbox layout with a different skin and back paddles. v5 "cleaner but PlayStation too round, Tarantula random". Real Tarantula is the orange 8K (smooth, black top inset), not the black Pro. His own pad is the GameSir Royale 2 (photo sent): round d-pad, M button, starry skin. Mockup v7 follows those photos, shapes and colours our own. 2026-12-25: he approved v8 (Tarantula 8K, PlayStation, Switch, black stars) after fixes: PlayStation touchpad centred in a closed panel, Tarantula paddles attached to the shell and shorter. Now in the Bindings screen.
  - Four Home mockups shown (`design/mockups/look-a..d.html`). He liked C (cool graphite, clay accent, soft shapes) and wants it clean. Applied to the whole app.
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
- A second accent colour.
- Colored badges, tinted banners, colored borders on boxes for status. Status = small dot + plain text.
- Rounded "pill" buttons and large radii.

- 2026-12-28: line-art snake judged "disgusting" (too many grey lines). Reworked: solid black body, ~110 thin white rib lines, thin white outline. Awaiting his verdict on mockup L.

- 2026-12-28: he had another AI draw the snake (vector, red/green/gold/white eyes+tongue, head logo, app icon). He likes red, also green and gold. Mockup M shows the whole app (Home, My presets, Pro presets, Share, Bindings, Backups) with an accent switch. Awaiting his pick. Note: the current accent in the app is terracotta; yellow was never used before.

- 2026-12-28: he picked the gold accent (#f0b429). Applied to the real app: accent token, head logo in the sidebar, gold snake on the Home camera card, new app icon. Warn color moved to orange so it stays distinct from the accent. Other screens only pick up the new accent for now.

- 2026-12-28: snake pieces judged "un peu trop prononcé": opacity lowered to ~0.35, pieces smaller, same on every page. He then said it is fine ("c'est good").

- 2026-12-28 (voice): "this is the design we keep for the app". The gold and snake look is final; screenshots kept in `design/shots/`.
