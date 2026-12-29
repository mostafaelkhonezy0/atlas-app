# Atlas design and code rules

The one reference for how Atlas looks and how its interface is built. Read it before adding a feature, and copy an existing
element instead of writing a new one.

## Tokens

Colour comes from these variables and from nothing else. A component never carries a hard-coded colour.

| token | dark (default) | light |
| --- | --- | --- |
| `--bg` | #111312 | #f3f4f6 |
| `--surface` | #1b1e1d | #ffffff |
| `--off` | #343635 | #d5d8dd |
| `--text` | #f2f3f3 | #15171a |
| `--muted` | #9a9f9d | #646a73 |
| `--accent` | #ffffff | #000000 |
| `--on-accent` | #16161a | #ffffff |

- **Dark is the default.** The user picks Dark, Light or Auto (Auto follows the system), and the choice is remembered.
- The accent is the theme's own ink: white in the dark theme, black in the light one. Atlas has no colour identity of its own
  (Mohamed, 2026-12-28: "remove our blue identity"); following the Windows accent is a switch that is off until it is asked for.
- There is no focus ring and no focus outline anywhere (Mohamed, 2026-12-29: "remove the outline around the search bar and the
  focus"). A field says where it is with its fill.
- Motion is one curve: `--motion: .3s cubic-bezier(.4, 0, .2, 1)`. **Nothing overshoots and nothing bounces.** With
  `prefers-reduced-motion` every transition stops.
- Type is IBM Plex Sans, and IBM Plex Sans Arabic for Arabic. The interface's icons are Lucide at 1.5 stroke; folders, drives
  and tags wear the Atlas icon set, a Freedesktop icon theme of our own (`crates/rf-app/assets/icon-themes/Atlas`).

## Surface

- No shadow, ever. One 1 px hairline separates a surface from what is behind it.
- No glass, no transparency, no blur, no gradients, no gloss.
- A section is the surface at radius 18 with 16 px of padding. A row is 12 px by 16 px.

## Components, at their exact sizes

| element | size and behaviour |
| --- | --- |
| check | 24 x 24, radius 7, border 2 px `--muted`; checked: `--accent` fill and border, white check |
| radio | 24 x 24 circle, border 2 px `--muted`; checked: `--accent` fill, white dot 10 px, scaled in |
| switch | 56 x 30, knob 28 x 20, top 5 px, leading edge 4 px, 24 px open; `--off` / `--accent`, knob white, direction ltr inside |
| seg | the bar is the frame grey of its theme: `#343635` in dark, `#d5d8dd` in light. The chosen part is the opposite pole: `#111312` with white text in dark, `#ffffff` with `#15171a` text in light. A part that is not chosen takes a wash of the theme's ink: `#ffffff` at 72 % in dark, `#3c4046` in light. Radius 99, padding 4; the indicator slides on `inset-inline-start`. **No blue.** |
| range | 32 px high, 4 px track (radius 4), fill from `--accent` to `--off` by `--p`, knob 30 x 20 white with a 1 px `--off` border |
| step | buttons 40 x 34, radius 12, value between 10 and 32, ltr inside |
| help | 32 x 32 circle, `--muted`, Hugeicons HelpCircle at 22; the explanation opens by `grid-template-rows` 0fr to 1fr |
| button | pill; the primary is the accent, everything else is a hairline or a quiet icon |

## Right to left

The layout mirrors, and the code uses logical properties: `margin-inline-start`, `inset-inline-start`, `padding-inline`. Never a
fixed left or right.

## One library, no copies

The design system (`crates/rf-app/src/design/`) is the only place an element is built. A screen uses the shared element; it does
not draw its own button, field, switch, check, radio, row, section, tab, menu, badge, progress bar or empty state.

1. Is there an element that already does this? Use it.
2. Does it need a variant? Add the variant to the shared element, with the reason in its doc comment.
3. Only when nothing fits, add a new element to the library - never inside a screen.

`scripts/check-ds.sh` fails a change that builds an element by hand outside the library; `scripts/ds-baseline.txt` records what is
left to move, and every consolidation commit lowers it. A pattern matches a function that **returns an element** and not any
function whose name looks like one, so `fn progress(&self) -> &Progress` (data) is not counted; a builder written inline inside a
screen, or with a signature split over several lines, is not caught either, and `docs/design-inventory.md` lists those by hand.

## Copy

- English and Arabic together. The key is the Turkish source string; a changed Turkish string is a new key, so every locale file
  moves with it in the same commit.
- A missing list (add-ons, themes) is a calm state in its own words, not a technical error and not a spinner that never ends.

## Decisions taken here (the reference does not settle them)

- **No accent choice.** The accent is the theme's ink - white on the dark theme, black on the light one - and the user does not
  pick a colour; following the Windows accent is a switch, and it is not offered until it is asked for (Mohamed, 2026-12-28). The
  settings card that offered a colour, a row of swatches and a hex field is gone, and the setting no longer reaches the accent.
- **No shadow on a surface.** The one exception is not a surface: a desktop icon's label draws a soft glow under its white letters so
  they stay readable over any wallpaper. That glow is a legibility device, and it is the only shadow left in the app.
- **A control in a narrow row takes its own line, full width**, inside the card's padding: the row wraps and the control is never
  squeezed against the edge. The seg is built for it - it caps at the row's width and its indicator is placed in percentages, so the
  bar shrinks with the row and the chosen part stays under its words.
- **The Appearance page's theme is a four-part seg** (System, Light, Dark, Black), not the four preview cards it used to be: the
  choice keeps its own colour, so Black's chosen part is `#000000` while the rest take the theme's opposite pole (Mohamed,
  2026-12-28). Nothing was removed: all four choices are still there.
- **An icon button is 28 px** in a page, 22 px in a list row, and it carries the tip the call builds; the settings pages' 32 px
  button became the library's 28 px one, and its glass variant went with the glass.
- **The help circle** is `CircleHelp` from the app's own icon set at 22 px in a 32 x 32 circle: the reference's HelpCircle is a
  Hugeicons glyph and the app carries Lucide, so the nearest glyph in the set that is already here is the one to use.
- **A step's buttons** are 40 x 34 at radius 12 with the value between them, 10 to 32 px wide, left to right inside whatever the
  page's direction: a number reads that way.
- **The chips** are two elements, not one: a filter pill (accent wash when chosen, full radius, 28 px) and a quiet text toggle (the
  card's fill and the full ink when chosen, radius 12, 28 px). The seg is neither: one indicator slides, the parts do not press.
