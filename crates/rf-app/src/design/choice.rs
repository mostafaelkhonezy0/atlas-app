//! A choice in a row of choices: the filter pill (the add-ons' sort, the themes' appearance) and the quiet text toggle (a tab in a
//! dialog). Neither is the seg: a seg is one control with one indicator, these are separate buttons, each with its own hover and its
//! own press. See DESIGN.md.

use gpui::*;
use rf_ui::{FluentBuilder as _, Icon, IconName as L};

use crate::theme::Palette;

/// A choice in a row: a pill, tinted when it is the one chosen. 28 px high, the accent for the chosen one and the quiet neutral for
/// the rest, so the row reads at a glance without a border on every item.
pub fn filter_pill(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, p: &Palette) -> Stateful<Div> {
    let over = if on { p.accent.opacity(0.2) } else { p.pressed };
    div()
        .id(id)
        .h(px(28.))
        .px_3()
        .flex()
        .items_center()
        // (the card's own corner, not a full capsule: a row of capsules beside the frame read as a second shape in the same
        // window, and the frame's softer corner is what the whole app uses - the user, 2026-12-30)
        .rounded(crate::theme::RADIUS_SM)
        .bg(if on { p.accent.opacity(0.14) } else { p.hover })
        .text_xs()
        .text_color(if on { p.accent } else { p.text_secondary })
        .font_weight(if on { FontWeight::MEDIUM } else { FontWeight::NORMAL })
        .cursor_pointer()
        .tab_index(0)
        .hover(move |s| s.bg(over))
        .child(label.into())
}

/// A tab in a dialog: quiet text, the card's own fill and the full ink once it is the chosen one. 28 px high so a row of them lines up
/// with the buttons beside it.
pub fn text_toggle(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .min_h(px(28.))
        .flex()
        .items_center()
        .rounded(crate::theme::RADIUS_SM)
        .text_sm()
        .cursor_pointer()
        .tab_index(0)
        .when(on, |d| d.bg(p.card_bg).text_color(p.text).font_weight(FontWeight::MEDIUM))
        .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.text_color(p.text).bg(p.pressed)))
        .child(label.into())
}

/// The filter pill with a symbol before its words (a check on the chosen one, a lock on one that cannot be changed).
pub fn filter_pill_icon(id: impl Into<ElementId>, icon: Option<L>, label: impl Into<SharedString>, on: bool, p: &Palette) -> Stateful<Div> {
    let ink = if on { p.accent } else { p.text_secondary };
    let mut pill = filter_pill(id, label, on, p).gap(px(6.));
    if let Some(i) = icon {
        pill = pill.child(Icon::new(i).size(px(12.)).text_color(ink));
    }
    pill
}
