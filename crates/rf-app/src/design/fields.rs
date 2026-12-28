//! The text fields: one search box for the whole program, and the field a menu edits. The look comes from `rf_ui::input`; what
//! belongs to Atlas is the shape of the box (a pill, the search icon, the clear button, the sizes), and that lives here so a screen
//! never composes its own.

use gpui::*;
use rf_ui::{Icon, IconName as L, tokens::{icon, input as field}};
use rf_ui::input::{Input, InputState};

use crate::text_menu::show_at;
use crate::theme::Palette;

/// The plain field a menu or a palette edits: no icon, no clear button.
pub fn input(state: &Entity<InputState>) -> Input {
    Input::new(state, show_at)
}

/// The search box: the search icon on the leading side and a clear button that says what it does.
pub fn search_field(state: &Entity<InputState>, p: &Palette) -> Input {
    input(state)
        .prefix(Icon::new(L::Search).size(icon::SM).text_color(p.text_secondary))
        .clear_button(crate::t!("Temizle"))
}

/// The search box in a page or a command bar.
pub fn search(state: &Entity<InputState>, p: &Palette) -> Input {
    // no frame and no focus shape (Mohamed, 2026-12-29: "remove the outline around the search bar and the focus"): the fill says
    // where the box is, and the hairline it used to carry turned into an accent ring the moment it had the keyboard. The toolbar
    // box is built the same way, so the two agree.
    search_field(state, p).filled(field::FORM_HEIGHT, p.hover)
}

/// The same box, sized for a toolbar (the Recycle Bin's search travels between the page and the command bar).
pub fn toolbar_search(state: &Entity<InputState>, p: &Palette) -> Input {
    search_field(state, p).filled(field::TOOLBAR_HEIGHT, p.hover).w(px(220.))
}

/// A palette's own box: a filled field with one symbol in front.
pub fn palette_input(state: &Entity<InputState>, p: &Palette, symbol: L) -> Input {
    input(state).filled(field::PALETTE_HEIGHT, p.hover)
        .prefix(Icon::new(symbol).size(icon::SM).text_color(p.text_secondary))
}
