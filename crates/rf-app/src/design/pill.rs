//! The pill: a short label with an optional symbol, in a tint or in the quiet neutral. Used for a badge on a row, a maker's mark and
//! a count. It is a pill whatever the size, and it never carries a colour that means nothing (DESIGN.md).

use gpui::*;
use rf_ui::{h_flex, Icon, IconName as L};

use crate::theme::Palette;

/// `tint`: the accent on a wash of the accent (a maker's mark, a count). Without it the pill is the quiet neutral.
pub fn pill(p: &Palette, icon: Option<L>, text: impl Into<SharedString>, tint: bool) -> AnyElement {
    // The tinted pill is the accent itself with the accent's own ink on it: the accent's words on a wash of the accent came out at
    // 3.4:1 on the dark surface, under the 4.5 a small text needs. White on `#0a2fc8` is 9.3:1.
    let (fg, bg, line) = if tint { (p.accent_text, p.accent, p.accent) } else { (p.text_secondary, p.hover, p.border) };
    h_flex()
        .flex_shrink_0()
        .h(px(20.))
        .px(px(7.))
        .gap_1()
        .items_center()
        // no capsule (Mohamed's controls file, 2026-12-30): a small badge takes a 6 px corner
        .rounded(px(6.))
        .border_1()
        .border_color(line)
        .bg(bg)
        .text_size(px(11.))
        .text_color(fg)
        .whitespace_nowrap()
        .children(icon.map(|i| Icon::new(i).size(px(11.)).text_color(fg)))
        .child(text.into())
        .into_any_element()
}
