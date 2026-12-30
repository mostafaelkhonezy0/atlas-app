//! The surfaces everything sits on: a card and the hairline between two rows. A screen chooses what goes inside; it does not
//! restate the radius, the fill or the border. See DESIGN.md: no shadow, one 1 px hairline, concentric corners.

use gpui::*;
use rf_ui::{FluentBuilder as _, Icon, IconName, h_flex, v_flex};

use crate::theme::{self, Palette};

/// The shell of a page card: the surface fill, the 1 px hairline and the card radius, full width. A screen adds its own padding and
/// children. This is the page's card, not the Dock's: the Dock's cards are drawn at the Dock's own scale (see `dock/`).
pub fn page_card(p: &Palette) -> Div {
    page_card_with(p, p.card_bg)
}

/// The same shell on another fill (a settings row sits on `p.hover`, a page card on `p.card_bg`).
pub fn page_card_with(p: &Palette, fill: Hsla) -> Div {
    // no border on a card (Mohamed, 2026-12-28: "cut the outline down on anything that does not need it"): the fill is the step
    // off the page, and a border here only drew a second edge around the same shape
    let _ = p;
    div().w_full().rounded(theme::RADIUS).bg(fill)
}

/// The hairline between two rows of a card: one device pixel, the divider colour, full width.
pub fn divider(p: &Palette) -> Div {
    div().w_full().h(px(1.)).bg(p.divider)
}

/// The narrowest a row's words are drawn, logical px: below it the right side goes under the words instead of squeezing the title.
pub const WORDS_MIN: f32 = 160.0;

/// A settings row (a row on a settings page): the card's shell on the row fill, 56 px high at least, the title with the line under it, and what stands
/// at the right (a switch, a value, a button). When the words and the right side do not both fit, the right side goes under the words:
/// a long value once left a title one letter wide in a tile of two columns.
pub fn settings_row(p: &Palette, title: String, line: String, right: Vec<AnyElement>) -> AnyElement {
    page_card_with(p, p.hover)
        .child(
            h_flex()
                .min_h(px(52.))
                // the same padding on all four sides (Mohamed, 2026-12-30: the margins were not equal after the controls shrank)
                .p(px(12.))
                .gap_x_3()
                .gap_y(rf_ui::tokens::space::SM)
                .items_center()
                .flex_wrap()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(WORDS_MIN))
                        .child(div().text_sm().whitespace_normal().child(title))
                        .when(!line.is_empty(), |d| {
                            d.child(rf_ui::tokens::typography::CAPTION.apply(div()).whitespace_normal().text_color(p.text_secondary).child(line))
                        }),
                )
                .child(h_flex().flex_shrink_0().max_w_full().ml_auto().gap_3().items_center().children(right)),
        )
        .into_any_element()
}

/// The empty state: a symbol, the line that says what is not here, and the line under it that says what to do. It fills its room and
/// centres itself, so a screen drops it in where the list would have been. Neutral ink only: nothing is selected and nothing is wrong,
/// except when the caller passes a warning symbol - the symbol carries that, not the colour of the text.
pub fn empty(p: &Palette, icon: IconName, title: String, sub: &'static str) -> impl IntoElement {
    v_flex()
        .flex_1()
        .size_full()
        .items_center()
        .justify_center()
        .gap_2()
        .child(Icon::new(icon).size(px(40.)).text_color(p.text_tertiary))
        .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text).child(title))
        .when(!sub.is_empty(), |d| d.child(div().text_size(px(12.5)).text_color(p.text_secondary).child(sub)))
}
