//! The range, to Mohamed's controls file (2026-12-30): an 8 px track with a 4 px radius, the fill from the accent to the frame
//! grey, and a 26 x 26 white knob with an 8 px radius and the same three lines the switch's knob carries (12 px tall). The knob grows
//! to 112 % while it is dragged, about its own centre, on the program's one motion. No shadow, no glass, no circles and no capsules
//! in the track or the knob beyond the accent itself (DESIGN.md).

use gpui::*;
use rf_ui::FluentBuilder as _;

use crate::theme::Palette;

fn white(a: f32) -> Hsla {
    hsla(0., 0., 1., a)
}

/// One of the three lines on the thumb: a neutral grey, read against the white thumb in both themes.
fn sl_line() -> Div {
    div().w(px(SL_LINE_W)).h(px(SL_LINE_H)).rounded(px(1.0)).bg(rgb(0x8C8C8C))
}

/// The frame grey of the theme (the reference file's `--off`), the track's unfilled part and the knob's hairline.
pub fn off(p: &Palette) -> Hsla {
    if p.dark { rgb(0x343635).into() } else { rgb(0xD5D8DD).into() }
}

/// A box in the slider's inner space: where a part sits and how big it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thumb {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Thumb {
    /// The middle of the thumb across, which the tests measure the growth from.
    #[cfg(test)]
    pub fn centre_x(&self) -> f32 {
        self.x + self.w / 2.0
    }
}

/// The slider's box (the settings page's: its height with the 1 px focus border).
pub const SL_BOX_H: f32 = 24.0;
pub const SL_BORDER: f32 = 1.0;
pub const SL_TRACK_H: f32 = 8.0;
/// The track's radius and the thumb's (no capsules: the controls file's 4 and 8).
pub const SL_TRACK_RADIUS: f32 = 4.0;
pub const SL_THUMB_RADIUS: f32 = 8.0;
/// The three lines on the thumb, as on the switch's knob: 2 px wide, 3 px apart, 12 px tall.
pub const SL_LINE_W: f32 = 2.0;
pub const SL_LINE_H: f32 = 12.0;
pub const SL_LINE_GAP: f32 = 3.0;
/// The thumb at rest: a solid white square with an 8 px radius, 26 x 26.
pub const SL_REST_W: f32 = 26.0;
pub const SL_REST_H: f32 = 26.0;
/// The thumb while it is dragged or the pointer is down on it: 112 %, which is 29 x 29. No lens and no shadow (DESIGN.md).
pub const SL_HELD_W: f32 = 29.0;
pub const SL_HELD_H: f32 = 29.0;

/// The thumb's box relative to its resting box (`SL_REST_W` x `SL_REST_H`, the one the value places). The held thumb grows about the
/// centre, so the centre stays exactly on the value.
pub fn slider_thumb(held: bool) -> Thumb {
    let (w, h) = if held { (SL_HELD_W, SL_HELD_H) } else { (SL_REST_W, SL_REST_H) };
    Thumb { x: (SL_REST_W - w) / 2.0, y: (SL_REST_H - h) / 2.0, w, h }
}

/// Where the thumb's centre is in a slider `width` px wide for the share `frac` (0..=1) of the range: the centre travels from half a
/// resting thumb inside the left edge to half inside the right one. The pointer mapping (`slider_value_at` with `SL_REST_W`) is the
/// inverse of this, held or not.
#[cfg(test)]
pub fn slider_centre(width: f32, frac: f32) -> f32 {
    SL_REST_W / 2.0 + frac.clamp(0.0, 1.0) * (width - SL_REST_W)
}

/// Where the parts of a slider are, in the slider's inner box (`inner_w` wide: the box less its border). The elements are placed by
/// these numbers and the tests read the same ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderLayout {
    /// The track's left edge: half a resting thumb in.
    pub track_x: f32,
    pub track_w: f32,
    /// The accent part of the track.
    pub fill_w: f32,
    /// The left edge of the thumb's resting box.
    pub thumb_x: f32,
}

impl SliderLayout {
    /// The right end of the accent part, which is where the thumb's centre is.
    #[cfg(test)]
    pub fn fill_end(&self) -> f32 {
        self.track_x + self.fill_w
    }

    /// The thumb's centre, resting or held (it grows about it).
    #[cfg(test)]
    pub fn centre(&self, held: bool) -> f32 {
        self.thumb_x + slider_thumb(held).centre_x()
    }
}

pub fn slider_layout(inner_w: f32, frac: f32) -> SliderLayout {
    let track_w = (inner_w - SL_REST_W).max(0.0);
    let fill_w = frac.clamp(0.0, 1.0) * track_w;
    SliderLayout { track_x: SL_REST_W / 2.0, track_w, fill_w, thumb_x: fill_w }
}

/// The unfilled part of the track: white at 16 % (dark theme) or black at 14 % (light theme).
pub fn slider_track_fill(dark: bool) -> Hsla {
    if dark { rgb(0x343635).into() } else { rgb(0xD5D8DD).into() }
}

/// The track (4 px, round ends, filled with the accent up to the thumb's centre) and the thumb's box, as two absolutely placed
/// children for the slider's box (`inner_w` wide inside its border). `group` is the name the slider's root carries (`.group(group)`):
/// the thumb grows while the pointer is down on the slider; `dragging` keeps it grown for the length of a drag (the press state is
/// cleared when a drag starts).
pub fn slider_parts(id: usize, group: SharedString, p: &Palette, inner_w: f32, frac: f32, dragging: bool) -> (AnyElement, AnyElement) {
    let inner_h = SL_BOX_H - 2.0 * SL_BORDER;
    let at = slider_layout(inner_w, frac);
    let track = div()
        .absolute()
        .left(px(at.track_x))
        .top(px((inner_h - SL_TRACK_H) / 2.0))
        .w(px(at.track_w))
        .h(px(SL_TRACK_H))
        .rounded(px(SL_TRACK_RADIUS))
        .bg(slider_track_fill(p.dark))
        .child(crate::rtl::from_the_left(div()).h_full().w(px(at.fill_w)).rounded(px(SL_TRACK_RADIUS)).bg(p.accent))
        .into_any_element();
    let (rest, held) = (slider_thumb(false), slider_thumb(true));
    let now = if dragging { held } else { rest };
    // The knob of the reference file: 30 x 20 as a full pill, white with a 1 px border in the off colour, 1.2x while it is
    // dragged. No shadow and no glass: DESIGN.md.
    let mut thumb = div()
        .id(("hg-thumb", id))
        .absolute()
        .left(px(now.x))
        .top(px(now.y))
        .w(px(now.w))
        .h(px(now.h))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(SL_LINE_GAP))
        .rounded(px(SL_THUMB_RADIUS))
        .bg(white(1.0))
        .border_1()
        .border_color(off(p))
        .child(sl_line())
        .child(sl_line())
        .child(sl_line());
    if !dragging {
        thumb = thumb.group_active(group, move |mut s| {
            s = s.left(px(held.x)).top(px(held.y)).w(px(held.w)).h(px(held.h));
            s
        });
    }
    // the resting box sits at the value; the thumb in it grows about its centre
    let lane = div().absolute().left(px(at.thumb_x)).top(px((inner_h - SL_REST_H) / 2.0)).w(px(SL_REST_W)).h(px(SL_REST_H)).child(thumb).into_any_element();
    (track, lane)
}


// The slider control itself: a spec (what it changes), the pointer, the keys and the drag. It is here rather than in a screen
// because the Dock's size and opacity sliders use it too - the same control that the appearance page had.

/// Width of a slider's track and the thumb's size, in logical px.
pub const SLIDER_W: f32 = 220.;
pub const THUMB: f32 = 18.;

/// The value (0..=100) under the pointer: `left` and `width` are the slider's box, the thumb's centre travels from half a thumb
/// inside the left edge to half a thumb inside the right one. `thumb` is the thumb's width AT REST (the classic round one, or the
/// liquid capsule): a thumb that grows while it is held keeps its centre, so the mapping does not change under the pointer.
#[cfg(test)]
pub fn slider_value_at(x: f32, left: f32, width: f32, thumb: f32) -> u8 {
    slider_position_at(x, left, width, thumb, 100)
}

/// [`slider_value_at`] for a slider over the positions 0..=`max`.
pub fn slider_position_at(x: f32, left: f32, width: f32, thumb: f32, max: u8) -> u8 {
    let run = (width - thumb).max(1.0);
    (((x - left - thumb / 2.0) / run).clamp(0.0, 1.0) * f32::from(max)).round() as u8
}

/// The slider being dragged right now (its id), `usize::MAX` for none. Together with `cx.has_active_drag()` it says whether to draw
/// the thumb as the held glass lens: the press state of the element is cleared by GPUI when a drag starts.
pub static HG_DRAG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

/// The slider the pointer went down on and has not been let go from (its id), `usize::MAX` for none. A mouse-up anywhere else on the page
/// reaches every slider as a mouse-up-out; only the one that was pressed has a gesture to end.
pub static SLIDER_HELD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

/// What a key does to a slider that has the focus: the new value, or `None` for a key the slider does not take. Arrows move by 1,
/// Shift or Page Up / Down by 10, Home and End jump to the ends.
#[cfg(test)]
pub fn slider_key(value: u8, key: &str, shift: bool) -> Option<u8> {
    slider_key_in(value, key, shift, 100, 10)
}

/// [`slider_key`] for a slider over the positions 0..=`max` whose big step (Shift, Page Up / Down) is `big`.
pub fn slider_key_in(value: u8, key: &str, shift: bool, max: u8, big: u8) -> Option<u8> {
    let step = if shift { big } else { 1 };
    let v = value.min(max);
    Some(match key {
        "left" | "down" => v.saturating_sub(step),
        "right" | "up" => v.saturating_add(step).min(max),
        "pagedown" => v.saturating_sub(big),
        "pageup" => v.saturating_add(big).min(max),
        "home" => 0,
        "end" => max,
        _ => return None,
    })
}

/// What a slider drags: which of the five.
#[derive(Clone)]
pub struct SliderDrag(pub usize);

pub struct SliderGhost;
impl Render for SliderGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// What a slider is bound to: the positions 0..=`max` it offers, how to read the current one and what to do for each step. The
/// HyperGlass sliders are positions 0..=100; the Dock page's size slider (`dock::size_slider`) is positions 0..=20.
#[derive(Clone)]
pub struct SliderSpec {
    /// Tells the sliders apart (focus, drag, the lens): the HyperGlass ones are 0..=4.
    pub id: usize,
    pub max: u8,
    /// The step of Shift and of Page Up / Down.
    pub big: u8,
    /// The position the setting has now (read at a key press).
    pub get: std::rc::Rc<dyn Fn(&App) -> u8>,
    /// A step of a click, a drag or a key: the new position.
    pub apply: SliderStep,
    /// The pointer was let go: nothing more is coming for now. (Not called for keys: see the key handler.)
    pub release: Option<SliderEnd>,
}

/// What a slider does for a step (the new position) and at the end of a gesture.
pub type SliderStep = std::rc::Rc<dyn Fn(u8, &mut App)>;
pub type SliderEnd = std::rc::Rc<dyn Fn(&mut App)>;

/// The slider of a [`SliderSpec`], with its box and thumb as the HyperGlass sliders have them.
pub fn slider_for(spec: SliderSpec, p: &Palette, value: u8, focus: FocusHandle, dragging: bool) -> AnyElement {
    let id = spec.id;
    let max = spec.max.max(1);
    let value = value.min(max);
    let frac = f32::from(value) / f32::from(max);
    // the one range now: the reference knob, whatever the material (the glass branch is gone with the glass)
    let liquid = true;
    // the width the pointer mapping leaves the thumb at rest (a thumb that grows while held keeps its centre)
    let thumb_w = if liquid { SL_REST_W } else { THUMB };
    // (only the liquid thumb needs to know that the pointer is down on the slider; the classic slider stays as it was)
    let group: Option<SharedString> = liquid.then(|| format!("hg-slider-{id}").into());
    let bounds = std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
    let (apply_down, apply_drag, apply_key) = (spec.apply.clone(), spec.apply.clone(), spec.apply.clone());
    let (b_down, f_down) = (bounds.clone(), focus.clone());
    let (b_drag, b_probe) = (bounds.clone(), bounds.clone());
    let root = div()
        .id(("hg-slider", id))
        .when_some(group.clone(), |d, g| d.group(g))
        .relative()
        .w(px(SLIDER_W))
        .h(px(24.))
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(px(12.))
        .border_1()
        .border_color(transparent_black())
        .key_context(crate::actions::SLIDER_CTX)
        .track_focus(&focus)
        .focus(|s| s.border_color(p.accent))
        // (the probe records where the slider is; the mouse events do not carry the element's box)
        .child(canvas(move |b, _, _| b_probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full());
    let root = if let Some(group) = group {
        // a 4 px track and a capsule thumb that turns into a glass lens while it is held (no clip anywhere: it overhangs the box)
        let (track, lane) = slider_parts(id, group, p, SLIDER_W - 2.0 * SL_BORDER, frac, dragging);
        root.child(track).child(lane)
    } else {
        root.child(
            // the track, filled up to the thumb
            div()
                .absolute()
                .left(px(THUMB / 2.0))
                .right(px(THUMB / 2.0))
                .top(px(10.))
                .h(px(4.))
                .rounded_full()
                .bg(p.pressed)
                .child(crate::rtl::from_the_left(div()).h_full().rounded_full().bg(p.accent).w(relative(frac))),
        )
        .child(
            // The thumb's lane is the slider's inner width less one thumb, and the thumb sits at a share of it. Measured from the
            // box the children are placed in (not from SLIDER_W), so it agrees with the track and with the pointer mapping whatever
            // the border takes: the root's 1 px focus border made a thumb placed by SLIDER_W stick out by 2 px at the far right.
            div().absolute().top(px(3.)).left_0().right(px(THUMB)).h(px(THUMB)).child(
                div()
                    .absolute()
                    .top_0()
                    .left(relative(frac))
                    .size(px(THUMB))
                    .rounded_full()
                    .bg(p.card_bg)
                    .border_1()
                    .border_color(p.border)
                    .child(div().m(px(4.)).size(px(8.)).rounded_full().bg(p.accent)),
            ),
        )
    };
    let root = root
        .on_mouse_down(MouseButton::Left, move |e, window, cx| {
            window.focus(&f_down, cx);
            SLIDER_HELD.store(id, std::sync::atomic::Ordering::Relaxed);
            let b = b_down.get();
            apply_down(slider_position_at(f32::from(e.position.x), f32::from(b.left()), f32::from(b.size.width), thumb_w, max), cx);
            cx.stop_propagation();
        })
        .on_drag(SliderDrag(id), |_, _, _, cx| cx.new(|_| SliderGhost))
        .on_drag_move(move |e: &DragMoveEvent<SliderDrag>, window, cx| {
            if e.drag(cx).0 == id {
                if liquid && HG_DRAG.swap(id, std::sync::atomic::Ordering::Relaxed) != id {
                    // the thumb turns into the held lens at the first step of the drag, even when the value did not change
                    window.refresh();
                }
                // the same box as a click uses (the probe's), so a click and a drag agree on the value under the pointer
                let b = b_drag.get();
                apply_drag(slider_position_at(f32::from(e.event.position.x), f32::from(b.left()), f32::from(b.size.width), thumb_w, max), cx);
            }
        })
        // (the arrows get here only because `actions::SLIDER_CTX` keeps them from the file list's shortcuts)
        .capture_key_down({
            let get = spec.get.clone();
            let big = spec.big;
            move |ev: &KeyDownEvent, _, cx| {
                let now = get(cx);
                if let Some(v) = slider_key_in(now, ev.keystroke.key.as_str(), ev.keystroke.modifiers.shift, max, big) {
                    apply_key(v, cx);
                    // (no release here: a held key is a run of key presses, and a slider whose end does costly work (the dock's band
                    // and icons) would do it for each one. Whoever listens settles by itself once the steps stop.)
                    cx.stop_propagation();
                }
            }
        });
    let release = spec.release.clone();
    if !liquid && release.is_none() {
        return root.into_any_element();
    }
    // the thumb goes back to rest when the pointer is let go, on the slider or off it; a slider with something to do at the end of a drag
    // does it then
    let (release_in, release_out) = (release.clone(), release);
    root.on_mouse_up(MouseButton::Left, move |_, window, cx| {
        HG_DRAG.store(usize::MAX, std::sync::atomic::Ordering::Relaxed);
        window.refresh();
        if let Some(r) = &release_in
            && SLIDER_HELD.swap(usize::MAX, std::sync::atomic::Ordering::Relaxed) == id
        {
            r(cx);
        }
    })
    .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
        HG_DRAG.store(usize::MAX, std::sync::atomic::Ordering::Relaxed);
        window.refresh();
        if let Some(r) = &release_out
            && SLIDER_HELD.swap(usize::MAX, std::sync::atomic::Ordering::Relaxed) == id
        {
            r(cx);
        }
    })
    .into_any_element()
}

