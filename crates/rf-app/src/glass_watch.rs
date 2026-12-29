//! The dock retries lost glass. Popups keep their plain panel until they close.
//! This module owns the native attachments and the dock's separate material policy.

use std::time::Instant;

use gpui::{Context, Task, Window, WindowBackgroundAppearance};
use rf_win::glass::GlassState;

pub fn panel_fill(dark: bool, fallback: bool) -> gpui::Hsla {
    rf_ui::glass::panel_fill(dark, fallback, crate::settings::glass_available(), None)
}

/// [`panel_fill`] for the dock's popups: with Settings > Dock > "Flat background" a popup that has no glass is a solid panel, not
/// the dense see-through one (there is nothing blurred behind it, and the switch asks for no glass at all).
pub fn dock_panel_fill(dark: bool, fallback: bool) -> gpui::Hsla {
    let plain = crate::dock::look::plain();
    let flat = plain || crate::dock::look::popup_no_glass();
    if crate::dock::look::follows_app_theme() {
        if !fallback {
            let theme_dark = match crate::settings::theme_override() {
                crate::settings::ThemePref::Light => false,
                crate::settings::ThemePref::Dark | crate::settings::ThemePref::Black => true,
                crate::settings::ThemePref::System => dark,
            };
            return rf_ui::glass::panel_fill(dark, false, true, crate::themes::popup_card(theme_dark));
        }
        let p = crate::dock::look::app_theme(dark);
        let mut c = if !flat && p.custom_card {
            p.card_bg
        } else {
            gpui::rgb(crate::dock::look::solid_bar_rgb(&p).0).into()
        };
        c.a = if plain || !crate::settings::glass_available() { 1.0 } else { rf_ui::tokens::popup::DOCK_WASH };
        return c;
    }
    flat_panel_fill(dark, fallback, flat)
}

fn flat_panel_fill(dark: bool, fallback: bool, flat: bool) -> gpui::Hsla {
    let mut c = panel_fill(dark, fallback);
    if fallback && flat {
        c.a = 1.0;
    }
    c
}

/// The glass behind one popup window (menu level, dropdown list, flyout). Lives in the popup's view: dropping it, or [`release`],
/// takes the glass off the window.
///
/// [`release`]: PopupGlass::release
pub struct PopupGlass {
    hwnd: isize,
}

impl PopupGlass {
    /// Marks the window as a popup: its controls take the plain look and any glass left on a window the dock reused is taken off.
    /// Atlas has no glass, so this never asks the engine for any: [`fallback`](Self::fallback) is always true.
    pub fn start(hwnd: isize, _dark: bool) -> PopupGlass {
        Self::without_glass(hwnd)
    }

    pub fn start_panel(hwnd: isize, _dark: bool) -> PopupGlass {
        Self::without_glass(hwnd)
    }

    pub fn start_panel_thin_rim(hwnd: isize, _dark: bool, _rim_cap: f32) -> PopupGlass {
        Self::without_glass(hwnd)
    }

    pub fn start_panel_shaped(hwnd: isize, _dark: bool, _shape: [f32; 4], _radius_px: f32) -> PopupGlass {
        Self::without_glass(hwnd)
    }

    pub fn start_dock_panel(hwnd: isize, _dark: bool) -> PopupGlass {
        Self::without_glass(hwnd)
    }

    pub fn start_dock_panel_thin_rim(hwnd: isize, _dark: bool, _rim_cap: f32) -> PopupGlass {
        Self::without_glass(hwnd)
    }

    pub fn start_dock_panel_shaped(hwnd: isize, _dark: bool, _shape: [f32; 4], _radius_px: f32) -> PopupGlass {
        Self::without_glass(hwnd)
    }

    /// A popup that never gets glass: it keeps its plain fill and the engine is not asked. While the dock follows the app's theme a
    /// dock panel's window is reused across opens and may still hold the glass of an older build, so that glass is taken off first.
    fn without_glass(hwnd: isize) -> PopupGlass {
        if hwnd != 0 && crate::dock::look::follows_app_theme() {
            rf_win::glass::detach(hwnd);
            crate::glass::set_liquid_popup(hwnd, false);
        }
        // (a window kept from an earlier glass may still carry its capture exclusion: issue 2125)
        rf_win::glass::lift_leftover_exclusion(hwnd);
        PopupGlass { hwnd }
    }

    /// True while the popup has to paint its plain fill: always, there is no glass to wait for.
    pub fn fallback(&self) -> bool {
        true
    }

    /// Nothing is ever running behind a popup, so the watch has nothing to look at.
    pub fn done(&self) -> bool {
        true
    }

    /// Takes the liquid mark off the window. Safe to call twice, and without glass.
    pub fn release(&mut self) {
        if self.hwnd != 0 {
            crate::glass::set_liquid_popup(self.hwnd, false);
            self.hwnd = 0;
        }
    }
}

impl Drop for PopupGlass {
    fn drop(&mut self) {
        self.release();
    }
}

/// The glass behind a whole window of ours that is not the main window and not a popup (Properties, HyperDownload). It follows what
/// the main window does (`Workspace::start_glass`): the window opens on its own material (Mica), the glass is attached, and only
/// when the engine reports it is running does the window turn see-through. If the engine fails or lets go, the window goes back to
/// its material at once, so it is never see-through with nothing behind it. A popup's [`PopupGlass`] is not used here: it rounds
/// the corners small and marks the window as a popup, and these windows keep the system's own corners.
///
/// The view keeps one in a field, calls [`sync`](Self::sync) from every render and gives its own pointer to that field. Dropping it
/// (the window closed) takes the glass off the window.
#[derive(Default)]
pub struct WindowGlass {
    hwnd: isize,
    /// The engine has been told about the window (and must be told to let go of it).
    attached: bool,
    /// The glass has drawn and the window is see-through.
    shown: bool,
    /// The glass failed for this window: it stays on its material until the setting is left and chosen again, like the main window.
    failed: bool,
    dark: bool,
    /// Ends the watching task of an earlier attach.
    generation: u32,
    /// The material the window goes back to.
    base: WindowBackgroundAppearance,
}

impl WindowGlass {
    /// Tells the glass engine that this window was just brought back to view, so its capture
    /// exclusion is resent before the next frame (#2780, #4147).
    pub fn notify_shown(&self) {
        if self.attached && self.hwnd != 0 {
            rf_win::glass::shown(self.hwnd);
        }
    }

    /// One look from the view's render. `want`: the window should have glass (`theme::window_glass`); `base`: the material the window
    /// has without it (what it opened with). Starts the glass, follows the theme, takes it off when no longer wanted.
    pub fn sync<T: 'static>(
        &mut self,
        want: bool,
        dark: bool,
        base: WindowBackgroundAppearance,
        window: &mut Window,
        cx: &mut Context<T>,
        field: fn(&mut T) -> &mut WindowGlass,
    ) {
        self.base = base;
        if !want {
            // (choosing the glass again later tries again)
            self.failed = false;
            if self.attached {
                self.stop(window);
            }
            return;
        }
        if self.failed {
            return;
        }
        if self.attached {
            if self.dark != dark {
                self.dark = dark;
                rf_win::glass::set_dark(self.hwnd, dark);
            }
            return;
        }
        let hwnd = crate::look::window::hwnd_of(window);
        self.generation = self.generation.wrapping_add(1);
        if hwnd == 0 || !rf_win::glass::attach(hwnd, dark) {
            let why = match rf_win::glass::state(hwnd) {
                GlassState::Failed(why) => why,
                _ => "the window has no handle or the engine did not accept it".into(),
            };
            log::warn!("window glass: the window keeps its material: {why}");
            if hwnd != 0 {
                rf_win::glass::detach(hwnd); // clears the failed entry
            }
            self.failed = true;
            return;
        }
        self.hwnd = hwnd;
        self.attached = true;
        self.dark = dark;
        // this is a window the user works in: its glass may freeze while it is not in front, if the setting is on (as the main window's)
        rf_win::glass::set_freezable(hwnd, true);
        // The engine reports from its own thread, so ask it: every 50 ms until it has drawn (then the window turns see-through), and
        // after that every 500 ms, so a glass that is lost later is noticed within half a second.
        let generation = self.generation;
        cx.spawn_in(window, async move |this, cx| {
            loop {
                let Ok(shown) = this.update_in(cx, |t, _, _| field(t).shown) else { break };
                cx.background_executor().timer(poll_every(shown)).await;
                let Ok(go_on) = this.update_in(cx, |t, window, cx| field(t).check(generation, window, cx)) else { break };
                if !go_on {
                    break;
                }
            }
        })
        .detach();
    }

    /// One look at the engine's report. False when there is nothing more to watch.
    fn check<T: 'static>(&mut self, generation: u32, window: &mut Window, cx: &mut Context<T>) -> bool {
        if generation != self.generation || !self.attached {
            return false;
        }
        match rf_win::glass::state(self.hwnd) {
            GlassState::Failed(why) => {
                self.give_up(why, window, cx);
                false
            }
            // the engine no longer holds the window: it must not stay see-through
            GlassState::Off => {
                self.give_up("the engine no longer holds this window".into(), window, cx);
                false
            }
            GlassState::Running => {
                if !self.shown {
                    // the glass is on the window: now the scene may be see-through
                    self.shown = true;
                    crate::glass::forget_window(self.hwnd); // a glass that shows now has no lens yet: send them all again
                    crate::glass::set_shown(self.hwnd, true); // the palette thins its washes over the glass
                    window.set_background_appearance(WindowBackgroundAppearance::Transparent);
                    cx.notify();
                }
                true
            }
            // still starting: the window keeps its material
            GlassState::Starting => true,
        }
    }

    fn give_up<T: 'static>(&mut self, why: String, window: &mut Window, cx: &mut Context<T>) {
        log::warn!("window glass: giving up on this window, its own material is used: {why}");
        crate::glass::note_failure(&why);
        self.stop(window);
        self.failed = true;
        cx.notify();
    }

    /// Takes the glass off and puts the window's own material back. Safe to call without glass.
    fn stop(&mut self, window: &mut Window) {
        self.generation = self.generation.wrapping_add(1);
        let was_shown = self.shown;
        self.release();
        if was_shown {
            // "Transparent" turns on a window accent policy that the Mica calls do not turn off: clear it first so the material is clean
            window.set_background_appearance(WindowBackgroundAppearance::Opaque);
            window.set_background_appearance(self.base);
        }
    }

    /// Lets the engine go of the window and clears the app's marks of it (no window needed: also what a closing window does).
    fn release(&mut self) {
        if self.attached {
            rf_win::glass::detach(self.hwnd);
            crate::glass::set_shown(self.hwnd, false);
            crate::glass::forget_window(self.hwnd); // the engine drops the lenses with the glass
        }
        self.attached = false;
        self.shown = false;
    }
}

impl Drop for WindowGlass {
    fn drop(&mut self) {
        self.release();
    }
}

/// Nothing to watch: Atlas has no glass behind a popup, so the fill never changes and the popup's view needs no repaints. Kept as a
/// task so the popups that hold one compile and drop it with the window, as they did while the glass was there.
pub fn watch<T: 'static>(cx: &mut Context<T>, glass: fn(&mut T) -> Option<&mut PopupGlass>) -> Task<()> {
    let _ = glass;
    cx.spawn(async |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_a_flat_dock_a_popup_without_glass_is_solid_and_one_over_glass_is_not_touched() {
        for dark in [true, false] {
            assert_eq!(flat_panel_fill(dark, true, true).a, 1.0);
            assert_eq!(flat_panel_fill(dark, true, false), panel_fill(dark, true));
            assert_eq!(flat_panel_fill(dark, false, true), panel_fill(dark, false));
        }
    }

    #[test]
    fn a_popup_window_without_a_handle_keeps_its_fill_and_does_not_crash() {
        let mut g = PopupGlass::start(0, true);
        assert!(g.fallback() && g.done(), "a popup always paints its own fill now");
        g.release();
        g.release();
        assert!(!crate::glass::liquid(0));
    }
}
