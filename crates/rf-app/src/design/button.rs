//! The buttons: an icon on its own, and the two sizes the screens use. A screen names the action and the icon; the size, the
//! radius, the hover and the tooltip come from here. See DESIGN.md: the accent is for the primary button only, and every other
//! button is a hairline or a quiet icon.

use gpui::*;
use rf_ui::FluentBuilder as _;
use rf_ui::{Icon, IconName as L, tokens::icon};

use crate::theme::{self, Palette};

/// An icon button in a page: 28 px, the secondary ink, a soft fill under the pointer, and a tooltip that says what it does.
pub fn icon(id: impl Into<ElementId>, icon_name: L, tip: &'static str, p: &Palette) -> Stateful<Div> {
    let hover = p.hover;
    div()
        .id(id.into())
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_SM)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .tooltip(move |_, cx| rf_ui::tooltip::label(tip, cx))
        .child(Icon::new(icon_name).size(px(15.)).text_color(p.text_secondary))
}

/// The smaller one in a list row: 22 px, the pointer fills it with the pressed colour and lifts the ink, and the click stops at the
/// button so the row under it does not open.
pub fn icon_compact(
    id: impl Into<ElementId>,
    p: &Palette,
    icon_name: L,
    tip: &'static str,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .size(px(22.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_SM)
        .text_color(p.text_secondary)
        .cursor_pointer()
        .tooltip(move |_, cx| rf_ui::tooltip::label(tip, cx))
        .hover(|s| s.bg(p.pressed).text_color(p.text))
        .child(Icon::new(icon_name).size(icon::XS))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx)
        })
        .into_any_element()
}

/// A button in a page or a dialog: a pill, 32 px high. The primary one is the accent with the accent's ink; every other one is the
/// surface with a 1 px hairline, and it fills with `--hover` under the pointer and `--pressed` while it is held. A disabled one takes
/// half the ink and no click. This is the one button (DESIGN.md): a screen names the action, not the shape.
pub fn text(id: impl Into<ElementId>, label: impl Into<SharedString>, primary: bool, enabled: bool, p: &Palette) -> Stateful<Div> {
    let (hover, pressed) = (p.hover, p.pressed);
    let mut b = div()
        .id(id)
        .h(px(32.))
        .px(px(18.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_sm()
        .tab_index(0);
    b = if primary {
        b.bg(p.accent).text_color(p.accent_text).font_weight(FontWeight::MEDIUM)
    } else {
        b.bg(p.card_bg).text_color(p.text).border_1().border_color(p.border)
    };
    if enabled {
        b = if primary {
            b.cursor_pointer().hover(move |s| s.opacity(0.9)).active(move |s| s.opacity(0.82))
        } else {
            b.cursor_pointer().hover(move |s| s.bg(hover)).active(move |s| s.bg(pressed))
        };
    } else {
        b = b.opacity(0.45);
    }
    b.child(label.into())
}

/// The same button with a symbol before the label: a pill 32 px high, the icon at 15 px in the label's ink, 8 px before it.
pub fn text_icon(
    id: impl Into<ElementId>,
    icon_name: L,
    label: impl Into<SharedString>,
    primary: bool,
    enabled: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (hover, pressed) = (p.hover, p.pressed);
    let ink = if primary { p.accent_text } else { p.text };
    let mut b = div()
        .id(id)
        .h(px(32.))
        .px(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .rounded_full()
        .text_sm()
        .tab_index(0);
    b = if primary {
        b.bg(p.accent).text_color(ink).font_weight(FontWeight::MEDIUM)
    } else {
        b.bg(p.card_bg).text_color(ink).border_1().border_color(p.border)
    };
    if enabled {
        b = if primary {
            b.cursor_pointer().hover(move |s| s.opacity(0.9)).active(move |s| s.opacity(0.82))
        } else {
            b.cursor_pointer().hover(move |s| s.bg(hover)).active(move |s| s.bg(pressed))
        };
    } else {
        b = b.opacity(0.45);
    }
    b.child(Icon::new(icon_name).size(px(15.)).text_color(ink)).child(label.into())
}

/// An icon button whose tooltip is built at the call (a key, a path, a state): the same 28 px square as [`icon`], with the tip as a
/// `SharedString` instead of a `&'static str`.
pub fn icon_tip(id: impl Into<ElementId>, icon_name: L, tip: SharedString, p: &Palette) -> Stateful<Div> {
    icon_tip_state(id, icon_name, tip, false, px(28.), px(15.), p)
}

/// The icon button with a tooltip that can be **on**, in a box of `size` with a `glyph` symbol: on, it is the accent with the accent's
/// ink, so a switch that is on reads as on at a glance over any picture (#2382); off, it fills under the pointer and takes the muted
/// ink. [`icon_tip`] is this at 28 px and off; the title bar's buttons are the same button at 32 px with its own symbol size, so the
/// bar and a page share one drawing rather than two that drift apart.
pub fn icon_tip_state(id: impl Into<ElementId>, icon_name: L, tip: SharedString, on: bool, size: Pixels, glyph: Pixels, p: &Palette) -> Stateful<Div> {
    let hover = p.hover;
    let ink = if on { p.accent_text } else { p.text_secondary };
    div()
        .id(id)
        .size(size)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_SM)
        .cursor_pointer()
        .tab_index(0)
        .when(on, |d| d.bg(p.accent))
        .active(|s| s.opacity(0.8))
        .when(!on, move |d| d.hover(move |s| s.bg(hover)))
        .tooltip(move |_, cx| rf_ui::tooltip::text(&tip, cx))
        .child(Icon::new(icon_name).size(glyph).text_color(ink))
}

/// An icon button that can be on: a symbol that is on takes the accent's ink on a wash of the accent with an accent hairline, so a
/// filter that is filtering says so without a word.
pub fn icon_toggle(id: impl Into<ElementId>, icon_name: Option<L>, on: bool, tip: SharedString, p: &Palette) -> Stateful<Div> {
    let hover = p.hover;
    let ink = if on { p.accent } else { p.text_secondary };
    let mut b = div()
        .id(id)
        .size(px(28.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_SM)
        .border_1()
        .border_color(if on { p.accent } else { gpui::transparent_black() })
        .cursor_pointer()
        .tab_index(0);
    if !tip.is_empty() {
        b = b.tooltip(move |_, cx| rf_ui::tooltip::text(&tip, cx));
    }
    b = if on { b.bg(p.accent.opacity(0.14)) } else { b.hover(move |s| s.bg(hover)) };
    if let Some(i) = icon_name {
        b = b.child(Icon::new(i).size(px(15.)).text_color(ink));
    }
    b
}
