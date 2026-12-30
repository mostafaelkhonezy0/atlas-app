//! The switch: Freezer's own size (56 by 30, the knob 28 by 20, 5 px from the top and 4 px from the leading edge, so it travels
//! 24 px) with the controls file's shape and motion (2026-12-30): the three vertical lines on the knob, and the knob stretching
//! while it is held - the file's own proportion (about 1.16), not its size.
//!
//! The motion is the program's one curve: `--motion`, 0.3 s `cubic-bezier(.4, 0, .2, 1)`, on the knob's travel and on the track's
//! colour. Nothing overshoots and nothing bounces (Mohamed, 2026-12-28: the overshoot is out of the whole program). No shadow:
//! see DESIGN.md.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui::*;

use crate::theme::Palette;

/// The knob: the background the switch sits on, the inverse of the track (Mohamed, 2026-12-30: the enabled part takes the theme's
/// own ink, so the knob has to be the surface colour to read against it in both themes).
fn knob(p: &Palette) -> Hsla {
    p.card_bg
}

/// The three lines on the knob: the theme's second ink, read against the knob in both themes.
fn knob_line(p: &Palette) -> Hsla {
    p.text_secondary
}

/// The track, exactly as the reference file has it.
pub const SW_H: f32 = 30.0;
pub const SW_W: f32 = 54.0;
/// The knob: 28 x 20, 5 px from the top and 4 px from the leading edge, so it travels 24 px.
pub const SW_KNOB_W: f32 = 24.0;
pub const SW_KNOB_H: f32 = 24.0;
pub const SW_INSET_X: f32 = 3.0;
pub const SW_INSET_Y: f32 = 3.0;
/// The knob while it is held: the file's own proportion (37 of 32), so 32 of 28 here.
pub const SW_KNOB_HELD: f32 = 28.0;
/// The track's and the knob's radii (Mohamed's controls file: no circles, no capsules).
pub const SW_RADIUS: f32 = 7.5;
pub const SW_KNOB_RADIUS: f32 = 5.5;
/// The three lines on the knob, scaled to our knob: 2 px wide, 2 px apart, 10 px tall.
pub const SW_LINE_W: f32 = 2.0;
pub const SW_LINE_H: f32 = 10.5;
pub const SW_LINE_GAP: f32 = 2.0;
/// From one end to the other.
/// How far the knob goes: the track's width less the knob and the inset on both sides (54 - 24 - 6 = 24), so the margin is 3 px
/// whichever way it is set. (It was counted with one inset, and the knob touched the right edge when the switch was on.)
pub const SW_TRAVEL: f32 = SW_W - SW_KNOB_W - 2.0 * SW_INSET_X;
/// The track's colour and the knob's travel: the program's one motion.
pub const SW_SLIDE: Duration = Duration::from_millis(350);
/// A switch that was not built for this long was off the screen: it starts where it is instead of sliding to a value that changed
/// while it was away.
pub const SW_STALE: Duration = Duration::from_secs(2);

/// The off track: Mohamed's own grey, in both themes.
pub const SW_OFF: u32 = 0x343635;
/// The track of a switch that is on: the app's own dark, the same in both themes.
pub const SW_ON: u32 = 0x2C2E33;

/// `cubic-bezier(.4, 0, .2, 1)`, the program's one curve, as y for a given x in 0..=1. Solved the way a browser does it: x is
/// searched for the parameter that produces the time, then y is read at that parameter.
pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let (x1, y1, x2, y2) = (0.4, 0.0, 0.2, 1.0);
    let bez = |t: f32, a: f32, b: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    let mut t = x;
    for _ in 0..24 {
        let at = bez(t, x1, x2);
        if (at - x).abs() < 1e-4 {
            break;
        }
        if at < x {
            lo = t;
        } else {
            hi = t;
        }
        t = (lo + hi) / 2.0;
    }
    bez(t, y1, y2)
}

/// Where the knob's left edge is for `progress` (0 at the off end, 1 at the on end).
pub fn knob_x(progress: f32) -> f32 {
    SW_INSET_X + progress.clamp(0.0, 1.0) * SW_TRAVEL
}

/// The knob's box in the track's own coordinates.
pub fn knob_rect(progress: f32) -> Rect {
    Rect { x: knob_x(progress), y: SW_INSET_Y, w: SW_KNOB_W, h: SW_KNOB_H }
}

/// A box in logical px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The track's colour: the accent when on, Mohamed's grey when off, both at half strength when disabled.
pub fn track_colour(on: bool, disabled: bool, p: &Palette) -> Hsla {
    // The original drawing, back as it was (2026-12-30): the accent when on, Mohamed's grey when off. The ink and the border it
    // took for a while turned the switch inside out in the dark theme — a pale track with a dark knob where the drawing has a dark
    // track with a light one — and left the knob the colour of the window, so on a dark window it was not there at all.
    // Mohamed, 2026-12-30: dark when on (never the accent: the identity has one blue and it is the mark's), a light track when
    // off, and the knob white in both. A fixed dark, not the theme's ink: in the dark theme the ink is near-white and the white
    // knob would vanish into it.
    // (the identity's ink when on, the neutral border when off: no green and no blue in a control)
    let mut c = if on { p.text } else { p.border };
    if disabled {
        c.a *= 0.5;
    }
    c
}

/// What a switch remembers between two builds of the page: which way it is set and where its knob was when it last flipped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchMotion {
    on: bool,
    from: f32,
    since: Option<Instant>,
    seen: Instant,
}

impl SwitchMotion {
    pub fn new(on: bool, now: Instant) -> SwitchMotion {
        SwitchMotion { on, from: if on { 1.0 } else { 0.0 }, since: None, seen: now }
    }

    pub fn at(&self, now: Instant, animate: bool) -> f32 {
        match self.since {
            None => if self.on { 1.0 } else { 0.0 },
            Some(s) => progress(self.from, self.on, now.saturating_duration_since(s), animate),
        }
    }

    /// Whether the knob is still on its way (a frame has to be asked for).
    pub fn running(&self, now: Instant, animate: bool) -> bool {
        animate && self.since.is_some_and(|s| now.saturating_duration_since(s) < SW_SLIDE)
    }

    /// Takes what the setting says now; a flip starts a new slide from wherever the knob is.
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

/// The knob's progress `elapsed` after a flip from `from` towards `on`: the program's curve, or the end at once with animations off.
pub fn progress(from: f32, on: bool, elapsed: Duration, animate: bool) -> f32 {
    let to = if on { 1.0 } else { 0.0 };
    if !animate {
        return to;
    }
    let t = (elapsed.as_secs_f32() / SW_SLIDE.as_secs_f32()).clamp(0.0, 1.0);
    from + (to - from) * ease(t)
}

fn switches() -> std::sync::MutexGuard<'static, BTreeMap<String, SwitchMotion>> {
    static SWITCHES: Mutex<BTreeMap<String, SwitchMotion>> = Mutex::new(BTreeMap::new());
    SWITCHES.lock().unwrap_or_else(|p| p.into_inner())
}

/// The switch: the track and the knob. `toggle` runs on a click; a disabled switch takes none.
pub fn switch_track(id: ElementId, p: &Palette, on: bool, disabled: bool, toggle: impl Fn(&mut Window, &mut App) + 'static) -> AnyElement {
    let now = Instant::now();
    let animate = crate::settings::animations();
    let (value, running) = {
        let mut all = switches();
        let m = all.entry(id.to_string()).or_insert_with(|| SwitchMotion::new(on, now));
        (m.see(on, now, animate), m.running(now, animate))
    };
    let group: SharedString = format!("atlas-switch-{id}").into();
    let rest = knob_rect(value);
    // Held, the knob stretches towards the middle: rightwards from the off end, leftwards from the on end, so it stays inside the
    // track's rounded edge either way.
    let (held_x, held_w) = if value >= 0.5 {
        (SW_W - SW_INSET_X - SW_KNOB_HELD, SW_KNOB_HELD)
    } else {
        (SW_INSET_X, SW_KNOB_HELD)
    };
    let line = || {
        div().w(px(SW_LINE_W)).h(px(SW_LINE_H)).rounded(px(1.0)).bg(knob_line(p))
    };
    let knob = div()
        .id(ElementId::from((id.clone(), "knob")))
        .absolute()
        .left(px(rest.x))
        .top(px(rest.y))
        .w(px(rest.w))
        .h(px(rest.h))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(SW_LINE_GAP))
        .rounded(px(SW_KNOB_RADIUS))
        .bg(knob(p))
        .on_mouse_down(MouseButton::Left, |_, _, _| {})
        .active(move |s| s.left(px(held_x)).w(px(held_w)))
        .child(line())
        .child(line())
        .child(line());
    let mut track = div()
        .id(id)
        .group(group)
        .tab_index(0)
        .relative()
        .flex_shrink_0()
        .w(px(SW_W))
        .h(px(SW_H))
        .rounded(px(SW_RADIUS))
        .bg(track_colour(on, disabled, p))
        .child(
            canvas(
                move |_, window, _| {
                    if running {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .child(knob);
    if !disabled {
        track = track.cursor_pointer().on_click(move |_, window, cx| toggle(window, cx));
    }
    track.into_any_element()
}
