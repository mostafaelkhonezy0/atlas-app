# Atlas — the build-day brief

Written 2026-12-28 by the task agent whose task ends at 00:21 on the 29th. It is meant to be read alone: everything a new agent needs to
take the first build on 1 January is here, and the long session history is in `HANDOFF.md` beside this file.

**Note, 2027-01-02:** this brief is historical. The repo is now `1oneapps/freezer-app` (public, and Actions runs again), so the
`mostafaelkhonezy0/atlas` paths and the Actions blocker below are the state on 28 December and no longer apply.

---

## 0. The ground

- **Repo**: `mostafaelkhonezy0/atlas`, private. A fork of `gelenmedya/rustyfiles` (MIT, Rust + GPUI, a Windows file manager).
- **The product is called Atlas** in the interface, everywhere. No upstream name is visible anywhere a person looks (checked: every UI
  string, all 48 locale files, the window title, the single-instance name, the log file). Internal environment variables still say
  `RUSTYFILES_*`; they are not visible to a user and were left alone.
- **Mohamed's reference file is the authority for every visual decision**: `docs/design-system.html` in the repo. When this brief and that
  file disagree, that file wins.
- **Branches** (28 December, evening):

| branch | head | what it is |
| --- | --- | --- |
| `main` | `845fe23` | untouched; the last green build's parent |
| `ds-consolidation` | `f18d2e2` | all of the design-system work, ~70 commits ahead of `main` |
| `motion-calm` | `1658f36` | five commits above `ds-consolidation`: every overshoot and bounce set to zero |
| tag `known-good-2026-12-28` | `33ae483` | the last commit that produced a green Windows build (run 52273725747) |

**Merge order, agreed with Mohamed:** `ds-consolidation` onto a green build of its own first, then `motion-calm` on a build of its own.
Nothing merges before the first green build.

---

## 1. The blocker, and how to check it in one call

GitHub Actions for this private repo is stopped. Any dispatch finishes in seconds with **zero steps** and the annotation *"The job was not
started because recent account payments have failed or your spending limit needs to be increased"*.

```
POST /repos/mostafaelkhonezy0/atlas/actions/workflows/470983433/dispatches   {"ref":"main"}
GET  /repos/mostafaelkhonezy0/atlas/actions/runs?per_page=1        -> the newest run
GET  /repos/mostafaelkhonezy0/atlas/actions/runs/<id>/jobs         -> "steps": []
```

`steps: []` means still stopped. The repository has three workflows: `atlas-release.yml` (a build by hand: the MSI and the
portable zip), `atlas-shots.yml` (the screenshots, given the `run_id` of a finished release build) and `dead-code.yml` (the
`cargo check` gate, the only one that catches code that only tests use).

**While it is stopped: do not push to `main`, do not merge, do not publish a release or a tag.** Work goes to `ds-consolidation`.

---

## 2. How to work in this sandbox

- **There is no local compiler.** `cargo check --target x86_64-pc-windows-msvc` is SIGKILLed while compiling the `windows` crate (1 GB of
  RAM, no swap). Every build-dependent step waits for Actions.
- **Syntax gate**: `/workspace/check.sh <file.rs> ...` — it greps rustc's output for syntax errors only. Run it on every file you touch,
  before pushing. It catches an unbalanced brace and a stray quote, nothing else.
- **Design guard**: `scripts/check-ds.sh` fails when a screen draws a design-system element itself; `--update` accepts today's state.
- **i18n tools**: `scripts/i18n_source.py` (regenerates `_source.json`), `scripts/i18n_check.py` (exits 0 for all 48 locale files),
  `scripts/i18n_merge.py` (puts translations in), `scripts/i18n_todo.py` (what a locale is missing).
- **Pushing without a clone**: `/workspace/push_manifest.sh "<message>" manifest.txt` with `ATLAS_BRANCH=<branch>`. A manifest line is
  `repo/path=/local/file`. It builds blobs, a tree and a commit over the API. **It cannot delete a file**: for a deletion, send the tree
  with `{"path": ..., "mode": "100644", "type": "blob", "sha": null}`.
- **Credentials**: nothing in this repository needs one. A token, if a tool needs it, lives outside the tree and is
  never printed, pasted into a file or committed.
  message, a file or a log.
- **Preview pages**: `/workspace/ds2/*.html` with `base.css` (the Atlas tokens). Render with
  `google-chrome --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size=W,H --screenshot=...`.
  A light block inside a dark page needs the light variables set inline on that block — `.light` alone does nothing, the light values sit
  on `:root`.

---

## 3. What is done

### The design library — `crates/rf-app/src/design/`

| module | what it holds |
| --- | --- |
| `button.rs` | `text`, `text_icon`, `icon`, `icon_compact`, `icon_tip`, `icon_tip_state` (an icon button that can be **on**) |
| `choice.rs` | `filter_pill`, `filter_pill_icon`, `text_toggle` |
| `controls.rs` | `check`, `check_partial`, `radio` — 24 × 24, radius 7, 2 px border |
| `fields.rs` | `input`, `search_field`, `search`, `toolbar_search`, `palette_input` |
| `pill.rs` | the badge/pill |
| `range.rs` | the whole slider: `SL_*` constants, `SliderSpec`, `slider_for`, `slider_key_in`, `slider_position_at`, the drag statics |
| `seg.rs` | the segmented control (four parts on Appearance) |
| `surface.rs` | `page_card`, `page_card_with`, `divider`, `settings_row`, `empty`, `WORDS_MIN` |
| `switch.rs` | the 56 × 30 switch |

`design::help` and `design::step` were **deleted**: neither is in Mohamed's reference file and nothing used them.

**The names say what they draw.** `settings_row` is a settings row (five of the app's six `row`s are not), `page_card` is the page's card
(the Dock's cards are drawn at the Dock's own scale), `empty` is the empty state. Do not rename them back into something general.

### The guard counts drawings, not names

`scripts/check-ds.sh` reads each builder's body: a body that names `crate::design::…` is a wrapper and is not counted; a body that draws
the element itself is. Current baseline:

```
button 0   icon_button 1   row 4   card 7   badge 0   progress 0   context_menu 0   search_field 0   tabs 0   switch 0
```

- `icon_button 1` is `dock/right.rs`: drawn at the Dock's own scale (`plan::BUTTON * k`), with the Dock's palette plates.
- `row 4` are `dock_page::row` (preview cards, a per-row menu, note lines, the shell-holds-dock state), `desktop_page::row`,
  `properties_view::row` (a key/value line, no card) and `command_palette::row` (a result row with its shortcut column).
- `card 7` are the Dock's four panels, `quick_search/bar_look::card` (the Alt+Space window, which animates open), `linux_stubs::card` (an
  empty stub) and `taskbar_pin::card` (a wrapper one hop from the library, which the heuristic cannot see).
- Self-check the guard both ways after touching it: add a hand-built card, it must fail; remove it, it must pass.

### Screens converted

Organizer preview and editor, bulk rename, the conflict dialog, shelf view, the Recycle Bin and its settings, the whole Settings window
(through two wrappers, 68 + 2 call sites), bench view, the recent-tabs list, the add-ons page, properties, the Settings overview, disk
usage. The settings page's card is the library's page card, its row is `design::surface::settings_row` where it has no icon.

### Motion

`motion-calm` sets every overshoot and bounce to zero (start button, the control centre's unfold, the plan's lively bounce, the resize
bounce, the switcher plate, the feedback peak, the workspace rail) and `docs/motion.md` records what each one became. One motion only:
`.3s cubic-bezier(.4,0,.2,1)`.

### The glass

The interface is already solid: the window is solid (`solid_backdrop()` answers true whatever the configuration says), the settings page
no longer offers a material, and the HyperGlass card with its five sliders, its `Hg` enum and its two tests are deleted. What came out
without a build, and what still waits, is written down in **`docs/glass-removal.md`** — read it before touching anything glass-shaped.

### The file list (`folder_view`), 4 of 5 commits

| # | what | commit |
| --- | --- | --- |
| 1 | the column header follows the row's own scale; titles 11.5 px semibold; `ROW_SIZES` default 28 | `e08daca` |
| 2 | the rows — nothing to change: height, icon and text already come from `row_h()`, `RowIcons::new(.., row_h())` and `list_text_px()` | — |
| 3 | a selection is neutral everywhere; `selection_accent` removed | `74e44b4` |
| 4 | the empty state is `design::surface::empty` | `f18d2e2` |
| 5 | the toolbar — **not started**, see below | — |

### Quick access

One layout (the tiles: 112 px, the folder's symbol at 64 px over its name, then the files opened last as 30 px rows). The other two
layouts are deleted, not left behind a flag; the `ATLAS_QUICK_STYLE` environment variable is gone.

### Translations

`i18n_en.rs` had 16 Turkish keys twice; deduped. `_source.json` and `ar.json` both hold 4508 entries. The 22 `i18n::tx` pairs are keyed
`en:<English>`. 1034 moves (22 × 47) carried the old translations onto the new ids; the 5 new texts were written in Arabic and the other
47 locales took the English for now. "Word (with pictures)" became "Word (pages as pictures)" in the source and in the 46 files that
carried the English.

---

## 4. What is left, in the order it can be verified

1. **The first green build of `ds-consolidation`.** Nothing else can be trusted until it passes. Section 5 is the checklist.
2. **`motion-calm` on a build of its own**, then both merges in the agreed order.
3. **The glass stages** (`docs/glass-removal.md`, stages 1–6): the `rf-glass` crate and its two files, `liquid.rs` and `glass_preset.rs`,
   `glass_watch.rs`, `rf-win`'s blur paths, the screens' `if glass { .. } else { .. }` first arms, then `BackdropPref` and
   `MenuMaterial` down to one variant each with serde aliases keeping an old configuration readable.
4. **The Dock page's three glass rows** (`dock_opaque`, `dock_opacity`, `dock_adaptive_tone`) and the Glass page's fate. Removing them
   leaves that page with two function rows (`dock_icon_shadow`, `dock_performance`), so the page stops being a Glass page and its rows
   belong on the Dock page: `Section::Glass`, `Sub::AppearanceGlass`, the nav list, their tests and their strings move together.
   **`glass_preset.rs` goes with the Overview's "preset:glass" row**, not before; the `hg_*` fields go with the `rf-win` paths.
5. **The file list's toolbar** (commit 5 of 5). It is not a type change: `toolbar_chrome(available_width, explorer_look,
   has_settings_button)` is a layout with a `compact` mode, the fields are `text_menu::input`, the mode buttons are `toolbar::MODE_ICON`
   at a computed `chrome.mode_button_px`, and the breadcrumb measures its own segments with `text_system().layout_line(.., px(rem * 0.875),
   ..)` before deciding how many fit. Give it its own plan and a preview before writing it.
6. **The loading state's skeleton rows** — they have to be drawn by the list's own row renderer inside the virtualised list.
7. **The orphan translations** left by the HyperGlass deletion: `scripts/i18n_todo.py` lists what a locale is missing; removing an orphan
   means removing the pair from `i18n_en.rs` and the id from all 48 files in one commit.

---

## 5. The first-build checklist

**Before anything else:** does the build reach green at all? If it fails, these are the changes a type checker has never seen, in the order
they are most likely to be the cause:

1. `design::surface::settings_row(p, title, line, right)` and `page_card` / `page_card_with` / `empty` — every call site was updated by
   hand: `settings_overview` (6), `settings_view` (card, shell), `bench_view`, `properties_view`, `recent_tab_list`, `transfer_view`.
2. `theme::selected_item(p)` **lost its `cx` argument** — every call site updated: `folder_view` (3696, 8525, 8580, 8581, 12357, 14005),
   `recycle_view` (1436). A missed one is a type error.
3. `selection_accent` removed: the card on the Files page, its two `settings_spec` entries, and the test in `theme.rs` that now asserts a
   neutral selection for every number. The field itself is still in `Settings`, so an old settings file still loads.
4. `settings_view::card` now calls `design::surface::page_card_with(p, p.hover)` directly instead of `shell(p)`.
5. `folder_view`: `render_quick_access` lost its B/C branches and the `style` variable; `ROW_SIZES` default step is 28; the header's
   height is `self.row_h()`; `empty_state` is a two-line name for `design::surface::empty`.
6. `look/window.rs::button` calls `design::button::icon_tip_state(id, icon, tip, active, px(32.), icon::MD, p)` and keeps its
   `stop_propagation` on mouse-down.
7. `design/mod.rs` no longer declares `help` or `step`; both files are deleted from the tree.
8. `design/range.rs` no longer holds the HyperGlass `slider` (it moved back into `settings_view`, where `Hg` lives), and `liquid.rs` no
   longer re-exports the range's names — `control_centre`, `cc_model` and `settings_view`'s tests name `crate::design::range` directly.

**Symptoms that mean something broke** (each points at one of the changes above):

| what you see | where to look |
| --- | --- |
| rows overlap, or the scroll position drifts | the row height against the virtual list's pitch (`row_h()`, `ROW_SIZES`) |
| a row cannot be clicked, or the hit area is off | the header's height change vs the list's offset, `hits_name`, `name_targets` |
| the header and the columns disagree | `drawn_widths`, the header's own padding, `self.gutter()` |
| Settings panics on opening | a removed card still referenced (`selection_accent`, the HyperGlass card) |
| the Dock's size/opacity sliders are gone | the `design::range` names in `dock/size_slider.rs`, `dock/side_card.rs` |
| a row's selection looks blue again | `theme::selected_item_at` and `Palette::selection_border` |
| `check-ds.sh` fails on a new count | a screen started drawing the element itself |

---

## 6. Deviations from the plans, and settings that were removed

- **`selection_accent` was removed** (it was a visible row on the Files page). Mohamed approved it: a selection is neutral, the accent
  is for things that ask to be pressed. It belongs in the delivery report.
- **The loading state keeps its symbol and text** instead of the skeleton rows the plan promised: skeleton rows belong inside the
  virtualised list and need a build.
- **The toolbar (file list 5/5) is not started**, on purpose, with the reason in section 4.
- **The Quick access B and C layouts were deleted**, not left behind a switch.
- **The HyperGlass UI was deleted without a build**; `choose_glass`, `glass_preset.rs` and the `hg_*` fields stayed because live code
  reads them.
- **`design::help` and `design::step` were deleted** because Mohamed's reference file has neither.
- **`taskbar_pin::row` was renamed `card`**, and `check-ds.sh` was rewritten to read bodies. Both moved the baseline's numbers without a
  line of drawing changing; that is why `row` fell from 6 to 4 and `card` rose from 10 to 11 and then settled at 7.

---

## 7. What is not obvious from the code

- **A locale key is the fnv1a32 of the Turkish string** (`t!("Türkçe")`). An `i18n::tx("tr", "en")` pair is keyed `en:<English>` instead.
  A changed Turkish string is a **new id**, so all 48 locale files must move in the same commit, and Arabic must never miss a key.
- **`i18n_en.rs` is generated.** A raw `"` inside a string breaks the build; run `/workspace/check.sh` on it after any edit.
- **`scripts/i18n_source.py` refuses to run** if a key stands twice — that is how the 16 duplicated pairs were found.
- **Settings pages pin their rows by id in tests.** Removing a row means updating the ids list and the inert-state assertions in the same
  commit (`dock_page.rs` has `ids(Section::Glass)` and the "inert when solid" tests).
- **The Dock's cards and sliders are the Dock's own**, drawn at its scale; the library is the page's. Do not make one serve both.
- **The window is already solid.** `solid_backdrop()` answers true whatever the configuration says, so every glass path in `rf-win` is
  dead code today, not a live behaviour.
- **The `windows_file_explorer_theme` setting** changes several measures (header height used to, column padding, the icons). When a
  measure looks wrong, check whether that setting is on.
- **Screenshots and previews** live in `/workspace/ds2/` (pages) and `/downloads/` (PNGs). Every visual claim in this project was checked
  by reading the rendered PNG, never by trusting the code.
- **Mohamed's rules**: no release, no tag, no public post, nothing sent to him directly by a task agent, and the token never printed.
  Everything goes through main.

---

## 8. Arabic and RTL: reviewed, and what is left

Reviewed on 2026-12-28, screen by screen, by reading the code and rendering the arrangement:

- **The Arabic is complete**: `ar.json` holds all 4508 ids of `_source.json` (none missing, none extra), 4481 of them with Arabic
  letters, and the 27 without are product names and units (`Atlas Transfer`, `Dock`, `Alt+Tab`, `CPU`, `USB`, `NVMe SSD`, `1-10 MB`).
  The prose reads as written Arabic, not machine output. Four strings had no Arabic at all and were fixed (`5d65045`): `Adaptive layout`
  (which also held the wrong meaning), the "This copy was not installed with the setup program..." line, "Updates come from Atlas's own
  server.", and "Update page". `scripts/i18n_check.py` exits 0 for all 48 files.
- **RTL is a system, not a patch**: `i18n.rs` calls `gpui::set_layout_rtl(dir.is_rtl(lang))`, `rf-ui/src/icons.rs` mirrors the icons that
  carry a direction, and `crate::rtl` holds the direction helpers plus the bidi text helpers that keep a path or a size from swapping
  around neutral separators.
- **Fixed here**: the settings page indented its notes from the left in 17 places (`crate::rtl::indent`), the bookmarks bar measured what
  fits from the wrong edge and put its >> button at a fixed side, the transfer cards' numbers and corner, and the settings sliders' values
  (they now stand at the end the track fills towards in Arabic, not at the row's far side). Commits `5d65045`, `ac69ca6`, `103abe7`.
- **Left on purpose**: the Dock keeps its own layout (it is not a mirrored page).
- **Needs a build to confirm**: anything whose position comes from a measured box - the bookmarks bar's fit count and its drag preview,
  the emoji field's caret, the sliders' thumb - is correct by reading but has never run in Arabic on screen.

---

## 9. Decided against, and open questions

**The slider does not mirror in Arabic, on purpose.** The track fills from the left in every language, so in Arabic 0 % stands at the
left and 100 % at the right - against the reading direction. Windows in Arabic does mirror its sliders. Mirroring here is not one
`if`: the fill, the thumb's lane, the thumb, `slider_layout`, `slider_centre`, `slider_position_at` (the pointer) and `slider_key_in`
(the arrow keys) are all measured from the left, and four controls use them - the three settings sliders, the Dock's size, side and
opacity sliders, and the control centre's mixer, whose travel maths is `slider_layout`'s inverse. Upstream already hit this exact bug
(issue 6929: the fill went to the right while the thumb was measured from the left, and the two disagreed). It is one module to change -
`design/range.rs` and its tests - but it is the shared maths of four controls in two windows, and it has never been built. Do it on a
build day, with the pointer and the keys checked by hand, not blind.

**Open questions for Mohamed, none of them acted on:**
- The Appearance page still shows four preview cards for the theme (System, Light, Dark, Black/OLED) while the reference's seg has four
  parts. Replacing the cards with a seg would drop the OLED choice, so the cards stayed.
- The accent's "follow Windows" switch is not drawn, as agreed, until he asks for it.

**What was delivered before the build stopped** (for the delivery report): a portable Windows build,
`Atlas-0.1.1-win-x64-portable.zip`, 43,557,239 bytes, md5 `c1f5a6764b439ab59524472a47d0419a`, from run 52273725747 on commit `33ae483`
(the tagged one). Its three split parts were in `/downloads/parts/` on that machine; two of them were sent before he asked for the
sending to stop.
