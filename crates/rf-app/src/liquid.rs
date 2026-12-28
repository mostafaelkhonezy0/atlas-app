//! The "liquid" look of our own controls: the switch, the slider, the dropdown button and the rows of menus and dropdown lists, in the
//! spirit of iOS 27's Liquid Glass (capsules, a thumb that turns into a glass lens while it is held, dense frosted panels). Nothing is
//! copied from any kit; the numbers are the ones decided for atlas.
//!
//! WHEN: only in a window that shows glass and in the popups opened from one (`Palette::liquid`, decided by `glass::liquid`). In every
//! other window and over Mica, Acrylic and Solid the controls are what they always were. The accent stays the user's Windows accent
//! (the kit's green is not used).
//!
//! The geometry, the colours and the motion are pure functions here (tested); the few functions that build elements only put them on
//! the screen.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui::*;

use crate::theme::Palette;

/// A box in logical px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    #[cfg(test)]
    pub fn centre_x(&self) -> f32 {
        self.x + self.w / 2.0
    }

    /// The same box, `k` times as large in both directions about its centre.
    pub fn grown(&self, k: f32) -> Rect {
        let (w, h) = (self.w * k, self.h * k);
        Rect { x: self.x - (w - self.w) / 2.0, y: self.y - (h - self.h) / 2.0, w, h }
    }
}

fn white(a: f32) -> Hsla {
    hsla(0., 0., 1., a)
}

fn black(a: f32) -> Hsla {
    hsla(0., 0., 0., a)
}

/// A shadow with an offset and a blur (the element's `shadow_*` helpers are too heavy for a thumb).
fn shadow(y: f32, blur: f32, alpha: f32) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(y), black(alpha)).blur_radius(px(blur))]
}

// ---------------------------------------------------------------- the switch

pub const SW_W: f32 = 46.0;
pub const SW_H: f32 = 20.0;
/// The thumb's gap to the track's edge.
pub const SW_INSET: f32 = 1.0;
/// The thumb is a capsule: this much of the track's width and height.
pub const SW_THUMB_W: f32 = 0.58;
pub const SW_THUMB_H: f32 = 0.9;
/// While the pointer is held on it the thumb is this many times as large.
pub const SW_HELD: f32 = 1.3;
/// The thumb's slide from one end to the other.
pub const SW_SLIDE: Duration = rf_ui::tokens::motion::STANDARD;
/// A switch that was not built for this long was not on the screen (the page was closed): what it shows when it comes back is where it
/// starts, it does not slide to a value that changed while it was away. (The windows build their whole tree for every frame they draw,
/// so a switch that is on the screen is built at least when the pointer goes down on it.)
pub const SW_STALE: Duration = Duration::from_secs(2);

/// The thumb in the track's own coordinates. `progress` is 0 at the off end and 1 at the on end; `held`: the pointer is down on the
/// switch, so the thumb has grown (about its centre: it overhangs the track).
pub fn switch_thumb(progress: f32, held: bool) -> Rect {
    let (w, h) = (SW_W * SW_THUMB_W, SW_H * SW_THUMB_H);
    let travel = SW_W - 2.0 * SW_INSET - w;
    let rest = Rect { x: SW_INSET + progress.clamp(0.0, 1.0) * travel, y: (SW_H - h) / 2.0, w, h };
    if held { rest.grown(SW_HELD) } else { rest }
}

/// Where the thumb is `elapsed` after the switch flipped, having been at `from` (0..=1) then, on its way to the end `on` says. An
/// ease-out over [`SW_SLIDE`]; with animations off it is at the end at once.
pub fn slide_progress(from: f32, on: bool, elapsed: Duration, animate: bool) -> f32 {
    let to = if on { 1.0 } else { 0.0 };
    rf_ui::motion::fade(from, to, elapsed, SW_SLIDE, animate)
}

/// What a switch remembers between two builds of the page: which way it is set and where its thumb was when it last flipped. (The
/// page is rebuilt from the setting on every draw, so the slide has to live outside it.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchMotion {
    on: bool,
    from: f32,
    /// When it last flipped; `None`: it has not moved since it was first seen.
    since: Option<Instant>,
    /// When it was last built (see [`SW_STALE`]).
    seen: Instant,
}

impl SwitchMotion {
    /// A switch seen for the first time: at its end, no slide (a page that opens does not animate its switches).
    pub fn new(on: bool, now: Instant) -> SwitchMotion {
        SwitchMotion { on, from: if on { 1.0 } else { 0.0 }, since: None, seen: now }
    }

    pub fn at(&self, now: Instant, animate: bool) -> f32 {
        match self.since {
            None => slide_progress(self.from, self.on, SW_SLIDE, false),
            Some(s) => slide_progress(self.from, self.on, now.saturating_duration_since(s), animate),
        }
    }

    /// Whether the thumb is still on its way (a frame has to be asked for).
    pub fn running(&self, now: Instant, animate: bool) -> bool {
        animate && self.since.is_some_and(|s| now.saturating_duration_since(s) < SW_SLIDE)
    }

    /// Takes what the setting says now. When it flipped, a new slide starts from wherever the thumb is (a click in mid-slide turns it
    /// round without a jump). Returns the thumb's progress.
    pub fn see(&mut self, on: bool, now: Instant, animate: bool) -> f32 {
        if now.saturating_duration_since(self.seen) > SW_STALE {
            *self = SwitchMotion::new(on, now);
        }
        self.seen = now;
        if on != self.on {
            self.from = self.at(now, animate);
            self.on = on;
            self.since = Some(now);
        }
        self.at(now, animate)
    }
}

/// The track: ON is the app's accent, OFF a wash of white (dark theme) or black (light theme) at 16 %. A disabled switch has the track
/// at half strength.
pub fn switch_track_fill(on: bool, dark: bool, disabled: bool, accent: Hsla) -> Hsla {
    let mut c = if on {
        accent
    } else if dark {
        white(0.16)
    } else {
        black(0.16)
    };
    if disabled {
        c.a *= 0.5;
    }
    c
}

/// The thumb: solid white at rest; held, a glass lens (white at 55 %, see the rim); a disabled one light grey.
pub fn switch_thumb_fill(held: bool, disabled: bool) -> Hsla {
    if disabled {
        rgb(0xC8C8C8).into()
    } else if held {
        white(0.55)
    } else {
        white(1.0)
    }
}

// ---------------------------------------------------------------- the dropdown button and the rows of menus and lists

/// The closed dropdown button: a capsule, white at 10 % (dark) or black at 6 % (light), no border; a little stronger under the pointer.
pub fn dropdown_fill(dark: bool, hovered: bool) -> Hsla {
    match (dark, hovered) {
        (true, false) => white(0.10),
        (true, true) => white(0.15),
        (false, false) => black(0.06),
        (false, true) => black(0.10),
    }
}

/// The capsule behind the row under the pointer or the keyboard focus: white at 12 % (dark) or black at 6 % (light), no border.
pub fn highlight_fill(dark: bool) -> Hsla {
    if dark { white(0.12) } else { black(0.06) }
}

/// Measures of a menu or a list of options: the row, its highlight capsule, the panel's padding and the separators.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub row_h: f32,
    /// The highlight capsule's height (0 where there is no capsule).
    pub hl_h: f32,
    /// The panel's padding at the sides: the capsule is inset by this much from the panel's edge.
    pub pad_x: f32,
    /// The panel's padding above and below the rows.
    pub pad_y: f32,
    pub sep_h: f32,
    /// A separator's inset from the row area (the panel's own padding comes on top: 8 + 10 = 18 from the panel's edge).
    pub sep_inset: f32,
}

pub fn metrics(liquid: bool) -> Metrics {
    // Settings › "Compact menus", at the size of Windows' own: its classic menu's rows are 22 px apart at 100 % with 12 px text; ours
    // keep 2 px more for their rounded highlight
    let m = if crate::settings::compact_menus() {
        if liquid {
            Metrics { row_h: 26.0, hl_h: 22.0, pad_x: 6.0, pad_y: 4.0, sep_h: 7.0, sep_inset: 8.0 }
        } else {
            Metrics { row_h: 24.0, hl_h: 0.0, pad_x: 4.0, pad_y: 4.0, sep_h: 7.0, sep_inset: 0.0 }
        }
    } else if liquid {
        Metrics { row_h: 34.0, hl_h: 29.0, pad_x: 8.0, pad_y: 6.0, sep_h: 9.0, sep_inset: 10.0 }
    } else {
        Metrics { row_h: 32.0, hl_h: 0.0, pad_x: 4.0, pad_y: 4.0, sep_h: 9.0, sep_inset: 0.0 }
    };
    scaled(m, crate::settings::text_scale())
}

/// The measures for Settings › Appearance › "Text size": the rows, the panel's padding and the separators grow and shrink with the text,
/// as the rem paddings inside the rows do, in whole pixels.
fn scaled(m: Metrics, scale: f32) -> Metrics {
    let s = |v: f32| (v * scale).round();
    Metrics { row_h: s(m.row_h), hl_h: s(m.hl_h), pad_x: s(m.pad_x), pad_y: s(m.pad_y), sep_h: s(m.sep_h), sep_inset: s(m.sep_inset) }
}

/// The top of the highlight capsule for a row whose top is `row_top`: centred in the row.
pub fn highlight_top(row_top: f32, m: &Metrics) -> f32 {
    row_top + (m.row_h - m.hl_h) / 2.0
}

/// The column the tick lives in, at the leading edge, and the label's indent for the rows that have no tick.
pub const TICK_COL: f32 = 22.0;

/// Whether a level of a menu (or a list of options) reserves the leading tick column: in the liquid look when any row is ticked (a
/// list with no ticked row has no column to line up). The classic look ticks at the trailing edge or in the icon's place.
pub fn has_tick_column(liquid: bool, any_checked: bool) -> bool {
    liquid && any_checked
}

/// What a row has in the leading column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickSlot {
    /// The level has no column.
    None,
    /// The column, empty: the label lines up with the ticked rows.
    Blank,
    /// The tick.
    Tick,
}

pub fn tick_slot(column: bool, checked: bool) -> TickSlot {
    match (column, checked) {
        (false, _) => TickSlot::None,
        (true, false) => TickSlot::Blank,
        (true, true) => TickSlot::Tick,
    }
}

/// The leading tick column as an element (empty when the row has no tick).
pub fn tick_cell(slot: TickSlot, color: Hsla) -> Option<AnyElement> {
    use rf_ui::{Icon, IconName as L, tokens::icon};
    use rf_ui::FluentBuilder as _;
    match slot {
        TickSlot::None => None,
        s => Some(div().w(px(TICK_COL)).flex_shrink_0().flex().items_center().when(s == TickSlot::Tick, |d| d.child(Icon::new(L::Check).size(icon::SM).text_color(color))).into_any_element()),
    }
}

/// Whether a row of a scrolling list lies wholly inside its viewport (all four in window px): when it does not, moving the highlight to
/// it scrolls the list, and the capsule must not glide (the list moves under it at once: it would slide in from a row away).
pub fn row_in_view(view_top: f32, view_bottom: f32, row_top: f32, row_bottom: f32) -> bool {
    row_top >= view_top - 0.5 && row_bottom <= view_bottom + 0.5
}

/// How long the highlight capsule takes to glide to another row.
pub const GLIDE: Duration = rf_ui::tokens::motion::QUICK;

/// Where the capsule is `elapsed` after it was sent from `from` to `to` (px, in the list's own coordinates): an ease-out over
/// [`GLIDE`]; with animations off it is there at once.
pub fn glide_pos(from: f32, to: f32, elapsed: Duration, animate: bool) -> f32 {
    rf_ui::motion::fade(from, to, elapsed, GLIDE, animate)
}

/// One highlight capsule that moves (not a fade per row). Aimed at a place on every draw; a new place starts a glide from wherever the
/// capsule is at that moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    from: f32,
    to: f32,
    since: Option<Instant>,
}

impl Glide {
    /// The capsule at rest at `to` (its first sight: it appears there, it does not glide in).
    pub fn at(to: f32) -> Glide {
        Glide { from: to, to, since: None }
    }

    pub fn pos(&self, now: Instant, animate: bool) -> f32 {
        match self.since {
            None => self.to,
            Some(s) => glide_pos(self.from, self.to, now.saturating_duration_since(s), animate),
        }
    }

    /// Still on its way (a frame has to be asked for).
    pub fn running(&self, now: Instant, animate: bool) -> bool {
        animate && self.since.is_some_and(|s| now.saturating_duration_since(s) < GLIDE)
    }

    /// Aims the capsule at `to`; returns where to draw it now.
    pub fn aim(&mut self, to: f32, now: Instant, animate: bool) -> f32 {
        if (to - self.to).abs() > 0.01 {
            self.from = self.pos(now, animate);
            self.to = to;
            self.since = Some(now);
        }
        self.pos(now, animate)
    }

    /// Puts it at `to` without a glide (the list changed under it: a filter, a new menu).
    pub fn jump(&mut self, to: f32) {
        *self = Glide::at(to);
    }
}

/// The capsule itself, `top` px from the top of the list's content, as wide as the content. `fill`: a theme's own (issue 4980).
pub fn highlight_capsule(top: f32, m: &Metrics, dark: bool, fill: Option<Hsla>) -> AnyElement {
    div().absolute().left_0().right_0().top(px(top)).h(px(m.hl_h)).rounded_full().bg(fill.unwrap_or_else(|| highlight_fill(dark))).into_any_element()
}

#[cfg(test)]
mod tests {
    // (named imports: `super::*` would bring gpui's own `test` attribute along and shadow the standard one)
    use super::{
        Glide, SW_H, SW_STALE, SW_W, SwitchMotion, TickSlot, black, dropdown_fill, glide_pos, has_tick_column, highlight_fill,
        highlight_top, metrics, row_in_view, scaled, slide_progress, switch_thumb, switch_thumb_fill, switch_track_fill, tick_cell, tick_slot, white,
    };
    use crate::design::range::{SL_BOX_H, SL_REST_H, SL_REST_W, SL_TRACK_H, slider_centre, slider_layout, slider_thumb, slider_track_fill};
    use gpui::{Rgba, hsla};
    use std::time::{Duration, Instant};

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn rows_follow_the_text_size_in_whole_pixels() {
        let m = metrics(true);
        let big = scaled(m, 1.12);
        assert_eq!((big.row_h, big.hl_h, big.pad_x, big.pad_y, big.sep_h, big.sep_inset), (38.0, 32.0, 9.0, 7.0, 10.0, 11.0));
        let small = scaled(metrics(false), 0.87);
        assert_eq!((small.row_h, small.hl_h, small.pad_x, small.pad_y, small.sep_h, small.sep_inset), (28.0, 0.0, 3.0, 3.0, 8.0, 0.0));
        assert_eq!(scaled(m, 1.0), m);
    }

    #[test]
    fn the_switch_thumb_is_a_capsule_inside_a_2_3_to_1_track() {
        assert!(near(SW_W / SW_H, 2.3));
        let (off, on) = (switch_thumb(0.0, false), switch_thumb(1.0, false));
        assert!(near(off.w, 46.0 * 0.58) && near(off.h, 20.0 * 0.9), "0.58 of the width, 0.9 of the height: {off:?}");
        assert!(off.w > off.h, "a capsule, not a circle");
        // inset 1 px at both ends and above and below
        assert!(near(off.x, 1.0) && near(off.y, 1.0));
        assert!(near(on.x + on.w, 46.0 - 1.0) && near(on.y + on.h, 20.0 - 1.0));
        // in between it is in between, and the progress is kept in range
        let mid = switch_thumb(0.5, false);
        assert!(near(mid.x, (off.x + on.x) / 2.0));
        assert_eq!(switch_thumb(-3.0, false), off);
        assert_eq!(switch_thumb(7.0, false), on);
    }

    #[test]
    fn a_held_switch_thumb_is_1_3_times_as_large_about_the_same_centre() {
        for p in [0.0, 0.4, 1.0] {
            let (r, h) = (switch_thumb(p, false), switch_thumb(p, true));
            assert!(near(h.w, r.w * 1.3) && near(h.h, r.h * 1.3));
            assert!(near(h.centre_x(), r.centre_x()), "it grows where it is");
            assert!(near(h.y + h.h / 2.0, r.y + r.h / 2.0));
        }
        // at the ends and in height it overhangs the track: nothing may clip it, so the track carries no clip
        let h = switch_thumb(1.0, true);
        assert!(h.x + h.w > SW_W && h.y < 0.0 && h.y + h.h > SW_H);
    }

    #[test]
    fn the_thumb_slides_over_180_ms_with_an_ease_out() {
        let ms = Duration::from_millis;
        // to the on end from the off end
        assert_eq!(slide_progress(0.0, true, ms(0), true), 0.0);
        assert_eq!(slide_progress(0.0, true, ms(180), true), 1.0);
        assert_eq!(slide_progress(0.0, true, ms(900), true), 1.0);
        let half = slide_progress(0.0, true, ms(90), true);
        assert!(half > 0.5 && half < 1.0, "an ease-out is past the half way at half the time: {half}");
        let mut last = 0.0;
        for t in (0..=180).step_by(10) {
            let v = slide_progress(0.0, true, ms(t), true);
            assert!(v >= last, "it only goes forward");
            last = v;
        }
        // the way back
        assert_eq!(slide_progress(1.0, false, ms(0), true), 1.0);
        assert_eq!(slide_progress(1.0, false, ms(180), true), 0.0);
        // animations off: at the end at once
        assert_eq!(slide_progress(0.0, true, ms(0), false), 1.0);
        assert_eq!(slide_progress(1.0, false, ms(5), false), 0.0);
    }

    #[test]
    fn a_switch_that_flips_slides_and_one_that_is_first_seen_does_not() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let mut m = SwitchMotion::new(false, t0);
        assert_eq!(m.see(false, t0, true), 0.0);
        assert!(!m.running(t0, true), "a page that opens does not animate");
        // it is switched on
        assert_eq!(m.see(true, t0 + ms(1000), true), 0.0, "the slide starts where the thumb was");
        assert!(m.running(t0 + ms(1010), true));
        let mid = m.see(true, t0 + ms(1090), true);
        assert!(mid > 0.0 && mid < 1.0);
        assert_eq!(m.see(true, t0 + ms(1180), true), 1.0);
        assert!(!m.running(t0 + ms(1180), true), "no more frames once it is there");
        // switched off again in the middle of the slide: it turns round from where it is, without a jump
        let mut m = SwitchMotion::new(false, t0);
        m.see(true, t0, true);
        let at = m.see(true, t0 + ms(60), true);
        let back = m.see(false, t0 + ms(60), true);
        assert!(near(at, back), "no jump when it turns round: {at} {back}");
        assert_eq!(m.see(false, t0 + ms(60) + ms(180), true), 0.0);
        // animations off: it jumps, and nothing is running
        let mut m = SwitchMotion::new(false, t0);
        assert_eq!(m.see(true, t0, false), 1.0);
        assert!(!m.running(t0, false));
    }

    #[test]
    fn a_switch_that_was_away_comes_back_where_the_setting_is_without_sliding() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let mut m = SwitchMotion::new(false, t0);
        m.see(false, t0, true);
        // the page was closed; the setting changed meanwhile; it opens again
        let back = t0 + SW_STALE + ms(1);
        assert_eq!(m.see(true, back, true), 1.0, "it starts at its end");
        assert!(!m.running(back, true), "and nothing slides");
        // a switch that is built all the time slides when it flips, however long it rested
        let mut m = SwitchMotion::new(false, t0);
        let mut t = t0;
        for _ in 0..10 {
            t += SW_STALE - ms(1);
            m.see(false, t, true);
        }
        assert_eq!(m.see(true, t + ms(5), true), 0.0, "a click after a long rest still starts a slide");
        assert!(m.running(t + ms(10), true));
    }

    #[test]
    fn the_switch_colours_follow_the_sheet() {
        let accent = hsla(0.6, 0.8, 0.6, 1.0);
        assert_eq!(switch_track_fill(true, true, false, accent), accent, "ON is the app's accent, in both themes");
        assert_eq!(switch_track_fill(true, false, false, accent), accent);
        assert_eq!(switch_track_fill(false, true, false, accent), white(0.16));
        assert_eq!(switch_track_fill(false, false, false, accent), black(0.16));
        // disabled: the track at half strength
        assert!(near(switch_track_fill(true, true, true, accent).a, 0.5));
        assert!(near(switch_track_fill(false, true, true, accent).a, 0.08));
        // the thumb: solid white, then the glass lens, and light grey when disabled
        assert_eq!(switch_thumb_fill(false, false), white(1.0));
        assert_eq!(switch_thumb_fill(true, false), white(0.55));
        let grey = Rgba::from(switch_thumb_fill(false, true));
        assert!(near(grey.r, 200.0 / 255.0) && grey.a == 1.0);
        assert_eq!(switch_thumb_fill(true, true), switch_thumb_fill(false, true), "a disabled thumb does not turn to glass");
    }

    #[test]
    fn the_slider_knob_is_a_30_by_20_pill_that_grows_to_36_by_24_about_the_same_centre() {
        let (r, h) = (slider_thumb(false), slider_thumb(true));
        assert_eq!((r.w, r.h), (30.0, 20.0), "the reference file's knob");
        assert_eq!((h.w, h.h), (36.0, 24.0), "1.2x while it is dragged");
        assert_eq!((r.x, r.y), (0.0, 0.0), "the resting thumb is its resting box");
        assert!(near(r.centre_x(), SL_REST_W / 2.0) && near(h.centre_x(), SL_REST_W / 2.0), "the centre does not move when it grows");
        assert!(near(h.y + h.h / 2.0, SL_REST_H / 2.0));
        // the held thumb does not fit the 24 px box less its border by more than a couple of px: it is centred, so it overhangs evenly
        assert!(h.h <= SL_BOX_H);
    }

    #[test]
    fn the_slider_thumbs_centre_is_exactly_on_the_value_held_or_not() {
        // the elements are placed by `slider_layout`; the thumb's centre must be where the accent part of the track ends
        let inner = 218.0;
        for v in [0u8, 1, 37, 50, 99, 100] {
            let frac = f32::from(v) / 100.0;
            let at = slider_layout(inner, frac);
            for held in [false, true] {
                assert!(near(at.centre(held), at.fill_end()), "v={v} held={held}");
            }
        }
        let (first, last) = (slider_layout(inner, 0.0), slider_layout(inner, 1.0));
        assert!(near(first.centre(false), 15.0) && near(last.centre(false), inner - 15.0), "half a resting knob in from both ends");
        assert!(near(first.thumb_x, 0.0) && near(last.thumb_x + SL_REST_W, inner), "the resting box never leaves the inner box");
        assert!(near(last.track_x + last.track_w + SL_REST_W / 2.0, inner), "the track ends where the thumb's centre can reach");
        assert_eq!(slider_layout(inner, 5.0), last, "a share out of range is cut");
        assert_eq!(slider_layout(inner, -1.0), first);
        assert!(near(slider_centre(220.0, 0.0), 15.0) && near(slider_centre(220.0, 1.0), 205.0));
        assert_eq!(slider_centre(220.0, 5.0), slider_centre(220.0, 1.0), "a share out of range is cut");
        // the held knob overhangs the box at the ends (it is not clipped: the slider has no clip), by half its extra width
        assert!(near(slider_thumb(true).x, -3.0));
        // a box narrower than the thumb does not make a negative track
        assert_eq!(slider_layout(10.0, 0.5).track_w, 0.0);
    }

    #[test]
    fn the_slider_track_is_a_wash_that_follows_the_theme() {
        assert_eq!(slider_track_fill(true), white(0.16));
        assert_eq!(slider_track_fill(false), black(0.14));
        assert_eq!(SL_TRACK_H, 4.0);
    }

    #[test]
    fn the_dropdown_and_the_highlight_are_washes_of_white_or_black() {
        assert_eq!(dropdown_fill(true, false), white(0.10));
        assert_eq!(dropdown_fill(false, false), black(0.06));
        assert!(dropdown_fill(true, true).a > dropdown_fill(true, false).a && dropdown_fill(false, true).a > dropdown_fill(false, false).a);
        assert_eq!(highlight_fill(true), white(0.12));
        assert_eq!(highlight_fill(false), black(0.06));
    }

    #[test]
    fn rows_are_34_high_with_a_29_capsule_inset_8_in_the_liquid_look_only() {
        let (l, c) = (metrics(true), metrics(false));
        assert_eq!((l.row_h, l.hl_h, l.pad_x, l.pad_y), (34.0, 29.0, 8.0, 6.0));
        assert_eq!(l.sep_inset + l.pad_x, 18.0, "hairlines are 18 px in from the panel's edge");
        // the classic menu is what it always was
        assert_eq!((c.row_h, c.pad_x, c.pad_y, c.sep_h, c.sep_inset), (32.0, 4.0, 4.0, 9.0, 0.0));
        // the capsule is centred in its row
        assert_eq!(highlight_top(68.0, &l), 68.0 + 2.5);
        assert!(near(highlight_top(0.0, &l) + l.hl_h / 2.0, l.row_h / 2.0));
    }

    #[test]
    fn the_tick_moves_to_the_leading_edge_and_the_other_rows_make_room() {
        // classic: never a column
        assert!(!has_tick_column(false, true) && !has_tick_column(false, false));
        // liquid: a column when some row is ticked, none when none is
        assert!(has_tick_column(true, true));
        assert!(!has_tick_column(true, false));
        assert_eq!(tick_slot(true, true), TickSlot::Tick);
        assert_eq!(tick_slot(true, false), TickSlot::Blank, "the same column, so the labels line up");
        assert_eq!(tick_slot(false, false), TickSlot::None);
        assert_eq!(tick_slot(false, true), TickSlot::None, "no column, no tick here");
        assert!(tick_cell(TickSlot::None, white(1.0)).is_none());
    }

    #[test]
    fn a_row_partly_out_of_the_list_means_the_list_will_scroll() {
        // viewport 100..400 (a 300 px list)
        assert!(row_in_view(100.0, 400.0, 100.0, 134.0));
        assert!(row_in_view(100.0, 400.0, 366.0, 400.0), "touching the edge is inside");
        assert!(!row_in_view(100.0, 400.0, 380.0, 414.0), "cut at the bottom: the list scrolls");
        assert!(!row_in_view(100.0, 400.0, 80.0, 114.0), "cut at the top");
        assert!(!row_in_view(100.0, 400.0, 500.0, 534.0), "far below");
    }

    #[test]
    fn the_highlight_glides_over_120_ms_to_the_row_it_is_sent_to() {
        let ms = Duration::from_millis;
        assert_eq!(glide_pos(0.0, 100.0, ms(0), true), 0.0);
        assert_eq!(glide_pos(0.0, 100.0, ms(120), true), 100.0);
        assert_eq!(glide_pos(0.0, 100.0, ms(500), true), 100.0);
        let half = glide_pos(0.0, 100.0, ms(60), true);
        assert!(half > 50.0 && half < 100.0, "{half}");
        // upwards too
        assert!(glide_pos(100.0, 0.0, ms(60), true) < 50.0);
        // animations off: it is there at once
        assert_eq!(glide_pos(0.0, 100.0, ms(0), false), 100.0);
        assert_eq!(glide_pos(100.0, 3.0, ms(10), false), 3.0);
    }

    #[test]
    fn one_capsule_moves_and_a_new_aim_starts_from_where_it_is() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let mut g = Glide::at(2.5);
        assert_eq!(g.pos(t0, true), 2.5);
        assert!(!g.running(t0, true), "nothing to draw while it rests");
        // the same aim again: nothing happens
        assert_eq!(g.aim(2.5, t0, true), 2.5);
        assert!(!g.running(t0, true));
        // another row: the glide starts at the old place
        assert_eq!(g.aim(36.5, t0, true), 2.5);
        assert!(g.running(t0 + ms(10), true));
        let mid = g.aim(36.5, t0 + ms(60), true);
        assert!(mid > 2.5 && mid < 36.5);
        assert_eq!(g.aim(36.5, t0 + ms(120), true), 36.5);
        assert!(!g.running(t0 + ms(120), true), "no more frames once it has arrived");
        // sent on in mid-glide: from the place it has reached, not from the old target
        let mut g = Glide::at(0.0);
        g.aim(100.0, t0, true);
        let here = g.pos(t0 + ms(60), true);
        assert!(near(g.aim(200.0, t0 + ms(60), true), here));
        // animations off: it jumps, nothing runs
        let mut g = Glide::at(0.0);
        assert_eq!(g.aim(100.0, t0, false), 100.0);
        assert!(!g.running(t0, false));
        // a list that changed under it: no glide
        g.aim(50.0, t0, true);
        g.jump(7.0);
        assert_eq!((g.pos(t0, true), g.running(t0, true)), (7.0, false));
    }
}
