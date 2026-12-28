# Taking the glass out of Atlas

Mohamed's rule is that Atlas has no transparency, no blur and no glass anywhere. The interface already behaves that way: the window
is solid (`solid_backdrop()` answers true whatever the configuration says), no setting offers a material, and the switch, the fields
and the surfaces now live in the design system instead of `liquid.rs`. What is left is the machinery itself, and this is how it comes
out.

## Measured scope (2026-12-28, `crates/` only)

| measure | count |
| --- | --- |
| files that mention `glass` or `liquid` | 165 |
| mentions in all | 3975 |
| `rf-glass` crate (its own engine and GPU code) | 375 in 2 files |
| heaviest screens | `dock/host.rs` 313, `dock/grow_host.rs` 143, `dock/middle.rs` 126, `workspace.rs` 124 |
| modules that go entirely | `glass.rs` 758, `liquid.rs` 783, `glass_watch.rs` 592, `glass_preset.rs` 126, `rf-ui/src/glass.rs` 127 |

## Why it is not done by hand

None of it type-checks in this environment: the box has 1 GB of RAM and no swap, and `rustc` is killed with SIGKILL while compiling
the `windows` crate. Deleting a module and fixing its call sites without a type checker means the tree stays broken until a build runs,
which is exactly what we are avoiding. So the deletion happens where a build can answer back.

## The order, one commit each

1. **The crate itself.** Remove `rf-glass` from the workspace and from `rf-app`'s dependencies, and delete the two files. Nothing
   else compiles until the call sites are gone, so this is the commit that has to be done with a build.
2. **`liquid.rs` and `glass_preset.rs`.** The switch is already out (design/switch.rs), the slider and the dropdown button are the
   remaining users; each moves to the design system or goes.
3. **`glass_watch.rs`.** The backdrop watch that kept the desktop capture alive.
4. **`rf-win`'s blur paths.** The Dock's band backdrop and the window material calls; `solid_backdrop()` already keeps them from
   running, so this is dead code removal.
5. **The screens.** `dock/host.rs`, `grow_host.rs`, `middle.rs`, `workspace.rs`, `settings_view.rs`: each `if glass { .. } else { .. }`
   loses its first arm.
6. **The enums.** `BackdropPref` and `MenuMaterial` come down to a single variant, `LookBackdrop` to `None`; the serde aliases keep an
   old configuration readable.

## What "done" looks like

- `rg -i 'glass|liquid' crates --glob '*.rs'` returns nothing outside the changelog.
- `rg -i 'acrylic|mica' crates --glob '*.rs'` returns nothing but the serde aliases that read an old settings file.
- The first build after the change is green, and the screenshots of Settings and of the window show a plain surface.

## The rule: the glass goes, the controls stay

Removing the glass removes the **material** - the blur, the transparency, the refraction, the veil over it - and never a **setting a
person uses**. Anything that changes how Atlas behaves or reads stays, and it is redrawn on the design system's own elements
(`design::range`, `design::step`, `design::switch`, `design::choice`, `design::seg`). This table is the list to work from, setting by
setting, when the glass is deleted.

### Removed with the glass (they only shape a material)

| setting | field | why it goes |
| --- | --- | --- |
| HyperGlass frost | `hg_frost` | how much the backdrop behind the window is blurred |
| HyperGlass tint | `hg_tint` | how much colour the glass takes from the backdrop |
| HyperGlass refraction | `hg_refraction` | how the glass bends the backdrop |
| HyperGlass saturation | `hg_saturation` | the backdrop's colourfulness through the glass |
| HyperGlass surface | `hg_surface` | the veil Atlas puts over the glass for its own text |
| Flat when maximized | `hg_flat_maximized` | a glass behaviour: a maximized window was drawn flat |
| Freeze behind | `hg_freeze_behind` | a glass behaviour: the backdrop was not redrawn while unfocused |
| Glass presets | `glass_preset_card`, `glass_preset.rs` | presets of the material itself |
| Menu material | `menu_material` (`MenuMaterial`) | one variant is left already (`Solid`); the enum comes down to it |
| Backdrop | `backdrop` (`BackdropPref`) | `Solid` is the only one that can be drawn; the enum comes down to it |

### Kept: a function, redrawn on the design system

| setting | field | element it moves to |
| --- | --- | --- |
| Theme | `theme` | `design::seg`, four parts (done) |
| Icon theme and its pack | `icon_theme`, `icon_theme_pack` | the existing dropdown, on `design::choice` |
| Follow the Windows accent | `accent_use_windows` | not drawn; it is not offered until Mohamed asks |
| Background colour | `tint` | a colour row on `design::choice`. **Check first**: if it only ever coloured the glass, it belongs in the table above |
| Background image | `background_image` | a picker and a clear button (`design::button`). **Check first**: it must be drawn on the window's own surface, not only seen through the glass; if it was only ever seen through the glass it belongs above |
| Background opacity | `background_opacity` | `design::range`, with the same check |
| Text size | `text_percent` | `design::step` (10 to 32) |
| Compact window | `compact_window` | `design::switch` |
| Compact menus | `compact_menus` | `design::switch` |
| Compact items | `compact_items` | `design::switch` |
| ClearType text | `solid_cleartype` | `design::switch` |
| Animations, folder animations, and in tabs | `animations`, `folder_animations`, `folder_animations_on_tabs` | `design::switch` |
| Tabs fit their names, a tab shows the path | `tabs_fit_names`, `tab_shows_path` | `design::switch` |
| Bookmarks bar | `bookmarks_bar` | `design::switch` |
| The Dock's own settings | the `dock_*` fields | `design::switch`, `design::range`, `design::seg` (their own page) |

Nothing in the second table may disappear with the glass. If a control's only meaning was the material, it is in the first table; if it
changes what a person sees or does, it stays and gets a design-system element.

### Before `liquid.rs` goes: the slider that the Dock also uses

`settings_view::slider_for` draws **two different things**: the HyperGlass sliders (which go) and the Dock's own - the dock's size,
the side dock's size and the Dock's opacity (`dock_page::opacity_slider`, `dock::size_slider::control`). It picks between them with
`p.liquid`, and it is the only path to those Dock settings. So the order is:

1. ~~Move `SliderSpec`, `slider_for` and its keyboard and drag handling into `design::range`~~ **done 2026-12-28**: they live in
   `design::range` (`SliderSpec`, `SliderStep`, `SliderEnd`, `slider_for`, `slider_key_in`, `slider_position_at`, the two statics),
   drawn on the reference knob unconditionally - the classic branch and the glass branch are one, and `settings_view` re-exports
   them so every call site kept its name.
2. ~~Point the Dock's three sliders at `design::range`~~ **done 2026-12-28**: the re-export in `liquid.rs` is gone. Every remaining
   user names the library directly - `dock/control_centre.rs` (the mixer's track), `dock/cc_model.rs` (the thumb's travel), and
   `settings_view`'s own tests. `liquid.rs`'s test module now imports the moved names from `crate::design::range`, so the range has
   one home and one name.
3. ~~Delete the HyperGlass sliders and the glass page~~ **the page is done 2026-12-28**: the surface page no longer offers the glass
   presets or the five HyperGlass sliders; what is left on it is the menus' material, which is a function. `glass_preset_card`,
   `hyperglass_tuning`, `hyperglass_card` and the `Hg` enum are still in `settings_view.rs` as dead code - they are warnings only, and
   they come out with `glass_preset.rs` and `crate::glass`, which is the build-dependent part.

Deleting `liquid.rs` first would take the Dock's opacity and size controls with it, which is the one thing this page must not do.

### The Dock page's glass section (five rows, classified)

`Section::Glass` on the Dock page holds `dock_opaque`, `dock_opacity`, `dock_adaptive_tone`, `dock_icon_shadow` and `dock_performance`.
Going through them against the rule above:

| row | what it does | class |
| --- | --- | --- |
| `dock_opaque` | makes the islands opaque | **glass**: Atlas is solid always, so the switch is a no-op |
| `dock_opacity` | how much of what is behind the Dock shows through | **glass**: it is transparency, which Atlas does not have |
| `dock_adaptive_tone` | tints the islands towards the wallpaper | **glass**: it only means something over a see-through island (the row already goes inert when the Dock is solid) |
| `dock_icon_shadow` | the shadow under a Dock icon | **function**: it is a legibility device over any wallpaper, like the desktop label's glow, not a surface shadow |
| `dock_performance` | the Dock's cheaper drawing | **function**: it changes how the Dock runs, not what it looks like |

Removing the first three is a change to the Dock page's rows and to the tests that pin their states
(`dock_page.rs`, the ids list and the inert-when-solid assertions), so it belongs with the glass deletion and a build, not before.

## Done without a build (2026-12-28, `241fb48`)

The settings page's HyperGlass UI is gone: `glass_preset_card`, `hyperglass_tuning`, `hyperglass_card`, the `Hg` enum with its five
values and their titles and descriptions, the `slider` that drew one of them, and the two tests that pinned them
(`each_slider_reads_and_writes_its_own_setting`, `every_label_and_description_is_there`). `choose_glass` stayed: `glass_preset_select`
still calls it, and that box is still on the Overview page. The test module that used to be called `hyperglass_tests` is `page_tests`
now - it tests pages and drive letters, and the name was the only thing glass left in it.

Nothing that draws a control was deleted here: the five sliders went because nothing drew them any more (the surface page stopped
offering them earlier today), not because they were glass.

## Left for a build, with the reason

- **The Dock page's three glass rows** (`dock_opaque`, `dock_opacity`, `dock_adaptive_tone`) and the Glass page itself. Removing them
  leaves that page with two rows - `dock_icon_shadow` and `dock_performance` - and both are functions, so the page stops being a Glass
  page and its two rows belong on the Dock page. That is a navigation change (`Section::Glass`, `Sub::AppearanceGlass`, the nav list,
  their tests and their strings all move together), and it is the kind of edit a build has to answer.
- **`glass_preset.rs`** is still read by the Overview's "preset:glass" row (`settings_overview.rs:126`), so it goes when that row does,
  not before.
- **The `hg_*` fields** are still pushed into `rf_win::glass` by `settings.rs` and read by `addon_look` and `dock/control`, so they go
  with the `rf-win` paths, not before them.
- **`crate::glass`** (the module `glass.rs` and `glass_watch.rs`), the `rf-glass` crate, `liquid.rs`'s remaining fills and the
  `BackdropPref` / `MenuMaterial` enums: the build-dependent stages 1-6 above, unchanged.
