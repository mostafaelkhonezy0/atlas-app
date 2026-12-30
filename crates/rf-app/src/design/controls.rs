//! The small controls, to Mohamed's controls file (2026-12-30): the check and the single choice. The switch has its own file
//! because it carries the motion state. Nothing here draws a shadow and nothing here is a circle: the file rules circles and
//! capsules out of the whole program, so the single choice is the same square as the check and the group is what says it is one
//! of a set. The accent is the same blue in both themes.

use gpui::*;
use rf_ui::{Icon, IconName as L};

use crate::theme::Palette;

/// The box both controls draw: 20 x 20, radius 6, a 1.5 px border.
pub const BOX: f32 = 20.0;
pub const BOX_RADIUS: f32 = 6.0;
pub const BOX_BORDER: f32 = 1.5;
/// The tick inside the filled box.
pub const TICK: f32 = 12.0;
/// The square inside a partly chosen box: 7 x 7, radius 2.
pub const INNER: f32 = 7.0;
pub const INNER_RADIUS: f32 = 2.0;

/// The box before its state: the shared geometry, the accent fill when it is filled, and the muted ink border when it is not.
fn frame(p: &Palette, filled: bool) -> Div {
    div()
        .size(px(BOX))
        .flex_shrink_0()
        .rounded(px(BOX_RADIUS))
        .border(px(BOX_BORDER))
        .border_color(if filled { p.accent } else { p.text_secondary })
}

/// The check: 20 x 20, radius 6, a 1.5 px border in the muted ink; checked it fills with the accent and shows a white tick.
pub fn check(p: &Palette, checked: bool) -> Div {
    let box_ = frame(p, checked);
    if checked {
        box_.bg(p.accent).flex().items_center().justify_center().child(
            Icon::new(L::Check).size(px(TICK)).text_color(gpui::white()),
        )
    } else {
        box_
    }
}

/// The single choice: the same 20 x 20 square. Chosen it fills with the accent and shows the same white tick; what makes it one
/// of a set is the group it sits in, not a shape of its own.
pub fn radio(p: &Palette, chosen: bool) -> Div {
    check(p, chosen)
}

/// The check when only some of what it stands for is chosen: the same box, filled, with a 7 x 7 square inside it instead of a tick.
pub fn check_partial(p: &Palette) -> Div {
    frame(p, true).bg(p.accent).flex().items_center().justify_center().child(
        div().size(px(INNER)).rounded(px(INNER_RADIUS)).bg(gpui::white()),
    )
}
