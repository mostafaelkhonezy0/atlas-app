# Atlas interface inventory - first pass

Static count over `crates/rf-app/src` (the screens). "Sites" counts the places that draw the element, whether through a
shared helper or by hand; "own fn" counts screens that define their own builder for it, which is the duplication to remove.

| element | sites | screens | own `fn` in a screen | canonical element today |
| --- | --- | --- | --- | --- |
| button | 3 named builders left | - | all three are wrappers around `design::button`: `bench_view.rs`, `settings_view.rs` (68 call sites) and `look/window.rs` (a bar icon button that stops the press so the caption drag does not swallow it) | `design/button.rs` - `text`, `text_icon`, `icon`, `icon_compact` |
| icon button | 34 | 6 | `transfer_view.rs` 9, `downloads_view.rs` 8, `dock/right.rs` 8 | none shared |
| context menu | 23 | 7 | `folder_view.rs` 8, `dock/panel.rs` 4, `disk_usage.rs` 3 | none shared |
| row | 11 | 11 | one per screen | none shared |
| card | 11 | 11 | one per screen | none shared |
| badge / chip | 4 | 3 | `filter_strip.rs` (an icon button with an on state), `bench_view.rs` | `design/choice.rs` for the filter pill and the text toggle; `design/pill.rs` for a label |
| progress | 20 lines matched | 6 | one per screen | none shared |
| search field | 5 | 3 | `settings_view.rs` 3, `recycle_view.rs` 1, `text_menu.rs` 1 | none shared |
| switch | 0 hand-built | - | none: the two sites call the library | `design/switch.rs` (56 x 30, the one motion) |
| tabs | 3 | 3 | `archive_dialog.rs`, `ftp_ask.rs`, `dock/start.rs` | none shared |
| empty state | 1 | 1 | `folder_view.rs` | none shared |
| checkbox | 1 | 1 | `disk_usage.rs` | none shared |
| toast | 1 | 1 | `notif_model.rs` | none shared |
| skeleton, toolbar, dialog, sidebar row, scrollbar | 0 found by name | - | - | the dock builds its own toolbar and scroll areas inline |

## What this says

- The elements that exist in the hundreds (button, icon button, row, card, badge) have no shared element at all: each
  screen draws them. That is where the copies come from.
- The switch is done: `design/switch.rs` holds the reference geometry and the program's one motion, and the old glass
  `liquid::switch_track` is deleted (2026-12-28). The chips followed: `design/choice.rs` holds the filter pill and the text
  toggle, and three screens now call it.
- Search has three separate implementations for the same job (Settings, the Recycle Bin, the text menu).

## Order of work

1. ~~The switch~~ done 2026-12-28 (`design/switch.rs`).
2. ~~The chips~~ done 2026-12-28 (`design/choice.rs`; `filter_strip.rs` still has its own icon chip).
3. One shared search field, used by Settings, the Recycle Bin and the text menu (`recycle_view.rs`'s is a helper, not a
   drawing, so the guard should stop counting it).
4. Row, card and badge: one element each, then move screens one at a time.
5. Button and icon button last, because they touch 50 screens.

`scripts/check-ds.sh` keeps the count from growing in the meantime; `scripts/ds-baseline.txt` records today's numbers.

## The rows and the cards, one by one (2026-12-28)

The count in `scripts/ds-baseline.txt` counts a function whose name is `row` or `card` and which returns an element. Going through
them shows that most are the page's own content, not a copy of a shared shell:

| function | what it is | what was done |
| --- | --- | --- |
| `properties_view::card` | the properties card | already `design::surface::card` + dividers |
| `settings_view::card` | one setting row | already through `shell()` = `surface::card_with(p, p.hover)` |
| `settings_view::card_body` | the inside of a setting row (icon, title, line, control) | its own layout; the shell comes from the library |
| `settings_overview::row` | a tile row: words on one side, controls on the other, wrapping | its own layout on the library's shell |
| `properties_view::row` | a key and a value with a copy button | its own layout; the card around it is the library's |
| `transfer_view::card` | a transfer's card | **converted** to `design::surface::card` |
| `bench_view::shell` | a panel's card shell | **converted** to `design::surface::card_with` |
| `recent_tab_list` panel | a floating list's card | **converted** to `design::surface::card` |
| `quick_search::bar_look::card` | the search tile, which morphs between a bar and a rectangle | its own shape, and it draws no shadow (the shadow list is empty) |
| `dock/{cc,menu,side,status}_card::card` | the inside of a Control Centre panel: rows of chips, one per part | content, not a shell: the dock host draws the panel around them |
| `dock/control_centre.rs::card` | a method on the view | the view's own composition |
| `linux_stubs::card` | the stub of the same panel on other platforms | a stub, and it stays one |
| `command_palette::row`, `desktop_page::row`, `dock_page::row`, `taskbar_pin::row` | a row of that page's own content | each is a layout of its own; the shell under it is the library's |

What is left in the baseline is therefore content, not duplication. The copies that were real - the shell restated by hand - are
gone, and the guard keeps a new one from appearing.
