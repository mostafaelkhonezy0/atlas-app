//! The glass engine's names, kept where the rest of the program calls them, with nothing behind them.
//!
//! Atlas draws no glass (Mohamed, 2026-12-29: "remove the glass entirely"): the window, the Dock and every popup paint their own solid
//! surface, so the engine that bent and frosted the screen behind a window is gone (`crates/rf-glass`, 13,475 lines of D3D11, DXGI
//! duplication and a pixel shader). This module keeps the names the call sites use so that removing the engine changes no other file:
//! every function answers what the engine answers for a window it never held - `Off`, no attach, no picture - and every setter does
//! nothing.

use std::time::Duration;

/// Where the engine is on a window. It is always [`GlassState::Off`] now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlassState {
    Off,
    Starting,
    Running,
    Failed(String),
}

/// The soft shadow around a shaped piece of glass. Kept for the options that name it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub opacity: f32,
    pub dy: f32,
    pub blur: f32,
}

impl Shadow {
    pub const SOFT: Shadow = Shadow { opacity: 0.26, dy: 4.0, blur: 22.0 };

    pub fn sanitized(self) -> Option<Shadow> {
        let ok = self.opacity.is_finite() && self.dy.is_finite() && self.blur.is_finite();
        (ok && self.opacity > 0.0 && self.blur > 0.0).then_some(Shadow { opacity: self.opacity.min(1.0), ..self })
    }

    pub fn alpha(&self, d: f32) -> f32 {
        let t = (d / self.blur.max(0.01)).clamp(0.0, 1.0);
        self.opacity * (1.0 - t * t * (3.0 - 2.0 * t))
    }

    pub fn reach(&self) -> f32 {
        self.blur + self.dy.abs()
    }
}

/// What the glass of one window was asked to be: its tint, its corner radius, its shape inside the window and its shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassOptions {
    pub dark: bool,
    pub radius_px: Option<f32>,
    pub cut_corners: bool,
    pub shape: Option<[f32; 4]>,
    pub shadow: Option<Shadow>,
    pub notch_ear: Option<[f32; 2]>,
}

impl GlassOptions {
    pub const fn window(dark: bool) -> GlassOptions {
        GlassOptions { dark, radius_px: None, cut_corners: false, shape: None, shadow: None, notch_ear: None }
    }

    pub fn sanitized(self) -> GlassOptions {
        let radius_px = match self.radius_px {
            Some(r) if !r.is_finite() => None,
            Some(r) => Some(r.max(0.0)),
            None => None,
        };
        let shape = self.shape.map(|s| if s.iter().all(|v| v.is_finite()) { [s[0], s[1], s[2].max(0.0), s[3].max(0.0)] } else { [0.0; 4] });
        let shadow = self.shadow.and_then(Shadow::sanitized);
        let notch_ear = self.notch_ear.and_then(|e| if e[0].is_finite() && e[1].is_finite() && e[0] > 1.0 { Some([e[0], e[1]]) } else { None });
        GlassOptions { radius_px, shape, shadow, notch_ear, ..self }
    }
}

/// The per-corner rim, the clip and the washes a piece of glass was drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassEffects {
    pub rim_edges: [f32; 4],
    pub clip_rect: Option<[f32; 4]>,
    pub opacity: f32,
    pub acrylic: f32,
    pub blur_under: f32,
    pub blur_under_dark: f32,
}

impl Default for GlassEffects {
    fn default() -> Self {
        Self { rim_edges: [1.0; 4], clip_rect: None, opacity: 1.0, acrylic: 0.0, blur_under: 0.0, blur_under_dark: 0.0 }
    }
}

impl GlassEffects {
    pub fn sanitized(self) -> Self {
        let rim_edges = self.rim_edges.map(|v| if v.is_finite() { v.clamp(0.0, 1.0) } else { 1.0 });
        let clip_rect = self.clip_rect.filter(|c| c.iter().all(|v| v.is_finite())).map(|c| [c[0].max(0.0), c[1].max(0.0), c[2].max(0.0), c[3].max(0.0)]);
        let opacity = if self.opacity.is_finite() { self.opacity.clamp(0.0, 1.0) } else { 1.0 };
        let acrylic = if self.acrylic.is_finite() { self.acrylic.clamp(0.0, 1.0) } else { 0.0 };
        let blur_under = if self.blur_under.is_finite() { self.blur_under.clamp(0.0, 1.0) } else { 0.0 };
        let blur_under_dark = if blur_under > 0.0 && self.blur_under_dark.is_finite() { self.blur_under_dark.clamp(0.0, 1.0) } else { 0.0 };
        Self { rim_edges, clip_rect, opacity, acrylic, blur_under, blur_under_dark }
    }
}

/// How the engine kept its windows out of the screen it captured. Nothing is captured now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureMode {
    Off,
    Session,
    Affinity,
}

pub fn capture_mode() -> CaptureMode {
    CaptureMode::Off
}

/// The lenses one window could hold at once.
pub const MAX_LENSES: usize = 8;

/// The four numbers that shaped the glass of every window at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookParams {
    pub frost: f32,
    pub tint: f32,
    pub refraction: f32,
    pub saturation: f32,
}

impl LookParams {
    pub const DEFAULT: LookParams = LookParams { frost: 52.0, tint: 50.0, refraction: 67.0, saturation: 62.0 };

    pub fn clamped(self) -> LookParams {
        let c = |v: f32, d: f32| if v.is_nan() { d } else { v.clamp(0.0, 100.0) };
        LookParams { frost: c(self.frost, Self::DEFAULT.frost), tint: c(self.tint, Self::DEFAULT.tint), refraction: c(self.refraction, Self::DEFAULT.refraction), saturation: c(self.saturation, Self::DEFAULT.saturation) }
    }
}

impl Default for LookParams {
    fn default() -> LookParams {
        LookParams::DEFAULT
    }
}

/// One lens: a clear piece of the glass over a row or a tab.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LensSpec {
    pub key: u64,
    pub rect: [f32; 4],
    pub clip: [f32; 4],
    pub radius: f32,
}

/// One frame of a lens, for the offscreen shots the tests drew.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LensShot {
    /// x, y, w, h.
    pub rect: [f32; 4],
    /// x, y, w, h; `None`: the whole glass.
    pub clip: Option<[f32; 4]>,
    pub radius: f32,
    /// 0 to 1.
    pub opacity: f32,
}

/// Kept for the screenshot path that lifted the engine's windows out of a capture; there is nothing to lift now.
pub struct RevealGuard;

pub fn reveal_for_capture() -> RevealGuard {
    RevealGuard
}

pub fn present_seq(_hwnd: isize) -> u64 {
    0
}

pub fn backdrop_luma(_hwnd: isize) -> Option<f32> {
    None
}

pub fn attach(_hwnd: isize, _dark: bool) -> bool {
    false
}

pub fn attach_with(_hwnd: isize, _opts: GlassOptions) -> bool {
    false
}

pub fn look() -> LookParams {
    LookParams::DEFAULT
}

pub fn freeze_when_behind() -> bool {
    false
}

pub fn state(_hwnd: isize) -> GlassState {
    GlassState::Off
}

pub fn any_active() -> bool {
    false
}

pub fn set_opening(_hwnd: isize, _on: bool) {}

pub fn set_rim_cap(_hwnd: isize, _cap: Option<f32>) {}

pub fn lift_leftover_exclusion(_hwnd: isize) {}

pub fn set_dark(_hwnd: isize, _dark: bool) {}

pub fn set_options(_hwnd: isize, _opts: GlassOptions) {}

pub fn set_effects(_hwnd: isize, _effects: GlassEffects) {}

pub fn detach(_hwnd: isize) {}

pub fn set_lens(_hwnd: isize, _slot: u8, _lens: Option<LensSpec>, _animate: bool) {}

pub fn set_look(_params: LookParams) {}

pub fn shown(_hwnd: isize) {}

pub fn set_flat_maximized(_on: bool) {}

pub fn set_tint_opacity_override(_opacity: Option<f32>) {}

pub fn set_freeze_when_behind(_on: bool) {}

pub fn pointer_over(_hwnd: isize) {}

pub fn set_freezable(_hwnd: isize, _on: bool) {}

pub fn exclude_from_capture(_hwnd: isize, _on: bool) {}

pub fn simulate_slide(from: [f32; 4], to: [f32; 4], _hz: f32) -> Vec<[f32; 4]> {
    vec![from, to]
}

/// Nothing is drawn offscreen: the shots that asked for a picture of the glass get an error saying so.
const NO_ENGINE: &str = "the glass engine is not part of Atlas";

pub fn render_offscreen(_src_bgra: &[u8], _src_w: u32, _src_h: u32, _rect: (i32, i32, u32, u32), _radius_px: f32, _scale: f32, _dark: bool) -> Result<Vec<u8>, String> {
    Err(NO_ENGINE.into())
}

pub fn render_offscreen_frames(_src: (&[u8], u32, u32), _rect: (i32, i32, u32, u32), _radius_px: f32, _scale: f32, _dark: bool, _frames: &[Vec<LensShot>]) -> Result<Vec<Vec<u8>>, String> {
    Err(NO_ENGINE.into())
}

#[allow(clippy::too_many_arguments)]
pub fn render_offscreen_look(_src: (&[u8], u32, u32), _rect: (i32, i32, u32, u32), _radius_px: f32, _scale: f32, _dark: bool, _params: &LookParams, _calm_small: bool, _frames: &[Vec<LensShot>]) -> Result<Vec<Vec<u8>>, String> {
    Err(NO_ENGINE.into())
}

pub fn render_offscreen_shape(_src: (&[u8], u32, u32), _window: (i32, i32, u32, u32), _opts: GlassOptions, _scale: f32, _params: &LookParams, _calm_small: bool) -> Result<Vec<u8>, String> {
    Err(NO_ENGINE.into())
}

/// Kept for the probe the capture check ran; nothing to probe.
pub fn wait_for_present(_hwnd: isize, _limit: Duration) -> bool {
    false
}
