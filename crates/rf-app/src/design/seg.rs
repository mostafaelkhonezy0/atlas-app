//! The appearance bar: equal parts on the frame grey, the chosen one in the opposite pole (black in the dark theme, white in the
//! light one), the indicator sliding on the logical inline start. No blue: Mohamed, 2026-12-28. The radii are the controls file's
//! (2026-12-30): 11 px on the bar, 8 px on the indicator, a 4 px padding, and nothing round.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui::*;

use crate::design::switch::ease;
use crate::theme::Palette;

/// The indicator's travel: the program's one motion (the controls file, 2026-12-30: 350 ms).
pub const SEG_SLIDE: Duration = Duration::from_millis(350);

/// Where a bar's indicator was and where it is going: the last choice it was built with, and when it changed.
#[derive(Clone, Copy)]
struct SegMotion {
    chosen: usize,
    from: usize,
    since: Option<Instant>,
    seen: Instant,
}

impl SegMotion {
    fn new(chosen: usize, now: Instant) -> SegMotion {
        SegMotion { chosen, from: chosen, since: None, seen: now }
    }

    fn at(&self, now: Instant, animate: bool) -> f32 {
        match self.since {
            None => self.chosen as f32,
            Some(s) => {
                let to = self.chosen as f32;
                if !animate {
                    return to;
                }
                let t = (now.saturating_duration_since(s).as_secs_f32() / SEG_SLIDE.as_secs_f32()).clamp(0.0, 1.0);
                self.from as f32 + (to - self.from as f32) * ease(t)
            }
        }
    }

    fn running(&self, now: Instant, animate: bool) -> bool {
        animate && self.since.is_some_and(|s| now.saturating_duration_since(s) < SEG_SLIDE)
    }

    fn see(&mut self, chosen: usize, now: Instant, animate: bool) -> f32 {
        if now.saturating_duration_since(self.seen) > Duration::from_secs(2) {
            *self = SegMotion::new(chosen, now);
        }
        self.seen = now;
        if chosen != self.chosen {
            self.from = self.at(now, animate).round() as usize;
            self.chosen = chosen;
            self.since = Some(now);
        }
        self.at(now, animate)
    }
}

fn bars() -> std::sync::MutexGuard<'static, BTreeMap<String, SegMotion>> {
    static BARS: Mutex<BTreeMap<String, SegMotion>> = Mutex::new(BTreeMap::new());
    BARS.lock().unwrap_or_else(|p| p.into_inner())
}

/// The bar's height, its padding and its radius, as in the reference file.
pub const SEG_H: f32 = 25.5;
pub const SEG_PAD: f32 = 3.0;
/// The bar's radius and the indicator's: the controls file's numbers.
pub const SEG_RADIUS: f32 = 8.0;
pub const SEG_INDICATOR_RADIUS: f32 = 6.0;

/// The bar itself: the frame grey in the light theme, and its dark-theme counterpart in the dark one - the same structure with the
/// theme's own degrees (Mohamed, 2026-12-28: "it is the counterpart of the other one").
pub fn bar_fill(p: &Palette) -> Hsla {
    if p.dark { rgb(0x343635).into() } else { rgb(0xD5D8DD).into() }
}

/// The colour of the chosen part: the opposite pole of the theme - the page ink in the dark one, the page white in the light one.
pub fn chosen_fill(p: &Palette) -> Hsla {
    // (Mohamed, 2026-12-30: the chosen part takes the theme's primary ink, not a pole of its own)
    p.text
}

/// The ink of a part that is not the chosen one: a wash of white on the dark bar, the dark ink on the light one.
pub fn idle_ink(p: &Palette) -> Hsla {
    if p.dark { hsla(0., 0., 1., 0.72) } else { rgb(0x3C4046).into() }
}

/// The ink on the chosen part: white on the black one, the dark ink on the white one.
pub fn chosen_ink(p: &Palette) -> Hsla {
    // (and its words the surface colour, so they read on the ink)
    p.card_bg
}

/// Where the indicator sits, as a fraction of the bar: `index` of `parts`, each part `(100% - 2 * padding) / parts` wide, the first
/// starting at the padding. The caller hands it to `inset_inline_start` so right-to-left needs nothing extra.
pub fn indicator_offset(index: usize, parts: usize) -> String {
    let parts = parts.max(1);
    format!("calc({pad}px + {index} * (100% - {double}px) / {parts})", pad = SEG_PAD, double = SEG_PAD * 2.0, index = index.min(parts - 1), parts = parts)
}

/// One part of a seg: its words, and the fill it takes when it is the chosen part (`None`: the theme's opposite pole).
pub struct Part {
    pub label: SharedString,
    pub fill: Option<Hsla>,
}

impl Part {
    pub fn new(label: impl Into<SharedString>) -> Part {
        Part { label: label.into(), fill: None }
    }

    /// The part takes this fill when it is chosen (the black theme is black, not the page's ink).
    pub fn with_fill(mut self, fill: Hsla) -> Part {
        self.fill = Some(fill);
        self
    }
}

/// The bar itself: `parts` equal parts, `width` px wide, the indicator under the chosen one on the logical inline start, each part a
/// button that calls `pick` with its index. The bar is the theme's frame grey and the chosen part the opposite pole, unless the part
/// names its own fill ([`Part::with_fill`]). Nothing is blue (Mohamed, 2026-12-28).
pub fn bar(
    id: &'static str,
    p: &Palette,
    parts: Vec<Part>,
    chosen: usize,
    width: f32,
    pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let n = parts.len().max(1);
    let chosen = chosen.min(n - 1);
    let pad = SEG_PAD;
    let on_fill = parts.get(chosen).and_then(|o| o.fill).unwrap_or_else(|| chosen_fill(p));
    // in a right-to-left window the row runs from the right, so the indicator takes the place counted from the left that the chosen
    // part has there (rtl::place_from_the_left, as the slider's stops and the video's timeline do)
    // the indicator slides on the program's one curve: where it was, where it is going, 350 ms
    let now = Instant::now();
    let animate = crate::settings::animations();
    let (at, running) = {
        let mut all = bars();
        let m = all.entry(id.to_string()).or_insert_with(|| SegMotion::new(chosen, now));
        let pos = m.see(chosen, now, animate);
        // the motion is a fraction of the way from the old part to the new one, so right-to-left needs nothing extra
        let (from_i, to_i) = (m.from, m.chosen);
        let from = crate::rtl::place_from_the_left(from_i, n, gpui::layout_rtl()) as f32;
        let to = crate::rtl::place_from_the_left(to_i, n, gpui::layout_rtl()) as f32;
        let frac = if to_i == from_i { to } else { from + (to - from) * (pos - from_i as f32) / (to_i as f32 - from_i as f32) };
        (frac, m.running(now, animate))
    };
    let pick = std::rc::Rc::new(pick);
    let mut bar = div()
        .id(id)
        .relative()
        .flex()
        .w(px(width))
        // (a narrow window: the bar never grows past the row it is in, and the parts share what is left)
        .max_w_full()
        .h(px(SEG_H))
        .rounded(px(SEG_RADIUS))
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
        .bg(bar_fill(p))
        .p(px(pad))
        // the indicator: a lane the width of the bar's inside, and the chosen part a share of it (percentages, so a bar squeezed
        // by a narrow window keeps the indicator under its part)
        .child(
            div()
                .absolute()
                .top(px(pad))
                .bottom(px(pad))
                .left(px(pad))
                .right(px(pad))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(at / n as f32))
                        .w(relative(1.0 / n as f32))
                        .rounded(px(SEG_INDICATOR_RADIUS))
                        .bg(on_fill),
                ),
        );
    for (i, part) in parts.into_iter().enumerate() {
        let take = pick.clone();
        let ink = if i == chosen { chosen_ink(p) } else { idle_ink(p) };
        bar = bar.child(
            div()
                .id(("seg-part", i))
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .cursor_pointer()
                .tab_index(0)
                .child(part.label)
                .on_click(move |_, window, cx| take(i, window, cx)),
        );
    }
    bar.into_any_element()
}
