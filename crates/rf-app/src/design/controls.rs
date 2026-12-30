//! The small controls: Freezer's own 24 px box, with the controls file's shape (2026-12-30): the check and the single choice. The switch has its own file
//! because it carries the motion state. Nothing here draws a shadow and nothing here is a circle: the file rules circles and
//! capsules out of the whole program, so the single choice is the same square as the check and the group is what says it is one
//! of a set. The accent is the same blue in both themes.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui::*;
use rf_ui::{Icon, IconName as L};

use crate::theme::Palette;

/// The box both controls draw: 24 x 24, radius 8, a 2 px border (Freezer's own size).
pub const BOX: f32 = 24.0;
pub const BOX_RADIUS: f32 = 8.0;
pub const BOX_BORDER: f32 = 2.0;
/// The tick inside the filled box.
pub const TICK: f32 = 14.0;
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

/// The check: 24 x 24, radius 8, a 2 px border in the muted ink; checked it fills with the accent and shows a white tick.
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

/// The single choice: the same 24 x 24 square. Chosen it fills with the accent and shows the same white tick; what makes it one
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

/// The tick's arrival: the controls file's bounce, `cubic-bezier(.3, 1.6, .6, 1)`, over 220 ms. The box grows a little past its
/// size and settles back, which is the bounce, without moving anything else in the row.
pub const BOUNCE: Duration = Duration::from_millis(220);

/// `cubic-bezier(.3, 1.6, .6, 1)` read as a size factor: 1 at both ends and about 1.09 at the top of the bounce.
pub fn bounce(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    1.0 + 0.18 * (x * (1.0 - x) * 4.0) * (1.0 - x)
}

#[derive(Clone, Copy)]
struct CheckMotion {
    checked: bool,
    since: Option<Instant>,
    seen: Instant,
}

fn checks() -> std::sync::MutexGuard<'static, BTreeMap<String, CheckMotion>> {
    static CHECKS: Mutex<BTreeMap<String, CheckMotion>> = Mutex::new(BTreeMap::new());
    CHECKS.lock().unwrap_or_else(|p| p.into_inner())
}

/// The check with the bounce: the same box, its size growing past 20 px for a moment when it is ticked or cleared. It needs an id to
/// remember the moment it changed, so a screen that has one uses this and [`check`] stays for the rows that have none.
pub fn check_bounce(id: impl Into<ElementId>, p: &Palette, checked: bool) -> AnyElement {
    let id = id.into();
    let now = Instant::now();
    let animate = crate::settings::animations();
    let (scale, running) = {
        let mut all = checks();
        let m = all.entry(id.to_string()).or_insert_with(|| CheckMotion { checked, since: None, seen: now });
        if now.saturating_duration_since(m.seen) > Duration::from_secs(2) {
            *m = CheckMotion { checked, since: None, seen: now };
        }
        m.seen = now;
        if checked != m.checked {
            m.checked = checked;
            m.since = Some(now);
        }
        match m.since {
            Some(s) if animate => {
                let t = (now.saturating_duration_since(s).as_secs_f32() / BOUNCE.as_secs_f32()).clamp(0.0, 1.0);
                (bounce(t), t < 1.0)
            }
            _ => (1.0, false),
        }
    };
    let size = px(BOX * scale);
    let mut box_ = frame(p, checked).size(size);
    if checked {
        box_ = box_.bg(p.accent).flex().items_center().justify_center().child(
            Icon::new(L::Check).size(px(TICK * scale)).text_color(gpui::white()),
        );
    }
    if running {
        box_ = box_.relative().child(
            canvas(
                move |_, window, _| window.request_animation_frame(),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size(px(0.)),
        );
    }
    box_.into_any_element()
}
