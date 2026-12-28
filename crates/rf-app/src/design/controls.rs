//! The small controls, at the sizes in the reference file: the check and the radio. The switch has its own file because it carries
//! the motion state. Nothing here draws a shadow, and the accent is the same blue in both themes.

use gpui::*;
use rf_ui::{Icon, IconName as L};

use crate::theme::Palette;

/// The check: 24 x 24, radius 7, a 2 px border in the muted ink; checked it fills with the accent and shows a white check.
pub fn check(p: &Palette, checked: bool) -> Div {
    let mut box_ = div()
        .size(px(24.))
        .flex_shrink_0()
        .rounded(px(7.))
        .border(px(2.))
        .border_color(if checked { p.accent } else { p.text_secondary });
    if checked {
        box_ = box_.bg(p.accent).flex().items_center().justify_center().child(
            Icon::new(L::Check).size(px(14.)).text_color(gpui::white()),
        );
    }
    box_
}

/// The radio: 24 x 24, a 2 px border in the muted ink; chosen it fills with the accent and a white dot of 10 px grows in.
pub fn radio(p: &Palette, chosen: bool) -> Div {
    let mut circle = div()
        .size(px(24.))
        .flex_shrink_0()
        .rounded_full()
        .border(px(2.))
        .border_color(if chosen { p.accent } else { p.text_secondary });
    if chosen {
        circle = circle.bg(p.accent).flex().items_center().justify_center().child(
            div().size(px(10.)).rounded_full().bg(gpui::white()),
        );
    }
    circle
}

/// The check when only some of what it stands for is chosen: the same box, filled, with a dash instead of a tick.
pub fn check_partial(p: &Palette) -> Div {
    div()
        .size(px(24.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.))
        .border(px(2.))
        .border_color(p.accent)
        .bg(p.accent)
        .child(Icon::new(L::Minus).size(px(14.)).text_color(gpui::white()))
}
