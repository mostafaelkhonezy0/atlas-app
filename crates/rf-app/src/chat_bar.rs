//! The AI chat as a bar of its own: a floating window low on the screen, above other programs' windows, where the conversation is a
//! column of bubbles and the question is typed along the bottom (Mohamed, 2026-12-29: not a window - a bar that floats at the
//! bottom, with the chat in it as bubbles).
//!
//! Nothing is done to the files from here: the bar asks, the model answers with a sentence and a plan, and a plan waits for its own
//! "Run" in a bubble before anything happens. Every step of a plan it runs is on the undo stack, as the dialog's were.

use std::path::PathBuf;

use gpui::*;
use rf_ui::input::{InputEvent, InputState};
use rf_ui::{FluentBuilder as _, h_flex, v_flex};

use crate::theme::Palette;

/// The bar's window: wide enough for a sentence and a path, short enough to stay out of the way. The bubbles fill it from the
/// bottom up, and the part above them is transparent.
const W: f32 = 760.;
const H: f32 = 420.;
/// How far the bar's bottom edge stands above the bottom of the screen.
const LIFT: f32 = 64.;

/// One line of the conversation.
struct Bubble {
    /// The person's own words (drawn at the trailing side), or Atlas's answer.
    mine: bool,
    text: String,
}

/// Opens the bar over the files picked and the folder they are in.
pub fn open(files: Vec<PathBuf>, folder: PathBuf, window: &mut Window, cx: &mut App) {
    ChatBar::open(files, folder, window, cx);
}

/// The chat bar's view: the bubbles, the plan waiting for its yes, and the box.
pub struct ChatBar {
    input: Entity<InputState>,
    focus: FocusHandle,
    bubbles: Vec<Bubble>,
    files: Vec<PathBuf>,
    folder: PathBuf,
    /// The ops of the last answer, waiting for the person to say yes.
    plan: Option<Vec<serde_json::Value>>,
    busy: bool,
}

impl ChatBar {
    fn new(files: Vec<PathBuf>, folder: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(crate::t!("Freezer'a bir şey sor…")));
        cx.subscribe_in(&input, window, |this, _, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.send(window, cx);
            }
        })
        .detach();
        let focus = cx.focus_handle();
        Self { input, focus, bubbles: Vec::new(), files, folder, plan: None, busy: false }
    }

    /// Opens the bar over the files picked and the folder they are in.
    pub fn open(files: Vec<PathBuf>, folder: PathBuf, window: &mut Window, cx: &mut App) {
        // no key: the dialog that sets one, as the right-click row does (and nothing is sent anywhere until it is set)
        let Some(_key) = crate::ai::key(cx) else {
            crate::ai::open_key_dialog(window, cx);
            return;
        };
        let bounds = cx.displays().first().map(|d| d.bounds());
        let origin = bounds.map_or_else(
            || point(px(200.), px(200.)),
            |b| {
                let x = b.origin.x + (b.size.width - px(W)) / 2.0;
                let y = b.origin.y + b.size.height - px(H) - px(LIFT);
                point(x, y)
            },
        );
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(origin, size(px(W), px(H))))),
            titlebar: None,
            focus: true,
            show: true,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        };
        let _ = cx.open_window_sync(opts, move |window, cx| {
            let view = cx.new(|cx| ChatBar::new(files.clone(), folder.clone(), window, cx));
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
            view
        });
    }

    /// Sends what was typed and shows what comes back.
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let said = self.input.read(cx).value().trim().to_string();
        if said.is_empty() || self.busy {
            return;
        }
        let Some(key) = crate::ai::key(cx) else {
            crate::ai::open_key_dialog(window, cx);
            return;
        };
        self.bubbles.push(Bubble { mine: true, text: said.clone() });
        self.input.update(cx, |s, cx| s.set_value("", window, cx));
        self.plan = None;
        self.busy = true;
        cx.notify();
        match crate::chat::converse(&said, &self.files, &self.folder, &key) {
            Ok((say, ops)) => {
                if !say.is_empty() {
                    self.bubbles.push(Bubble { mine: false, text: say });
                }
                if ops.is_empty() {
                    if self.bubbles.last().is_none_or(|b| b.mine) {
                        self.bubbles.push(Bubble { mine: false, text: crate::t!("Yapılacak bir şey yok.").to_string() });
                    }
                } else {
                    self.plan = Some(ops);
                }
            }
            Err(e) => self.bubbles.push(Bubble { mine: false, text: e }),
        }
        self.busy = false;
        cx.notify();
    }

    fn bubble(&self, b: &Bubble, p: &Palette, ix: usize) -> AnyElement {
        let fill = if b.mine { p.pressed } else { p.card_bg };
        let ink = if b.mine { p.text } else { p.text };
        let card = div()
            .id(("chat-bubble", ix))
            .max_w(px(560.))
            .rounded(px(14.))
            .px_3()
            .py_2()
            .bg(fill)
            .text_sm()
            .text_color(ink)
            .whitespace_normal()
            .child(b.text.clone());
        h_flex().w_full().when(b.mine, |d| d.justify_end()).child(card).into_any_element()
    }
}

impl Render for ChatBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let mut col = v_flex().size_full().justify_end().gap_2().p_4().track_focus(&self.focus);
        let bubbles: Vec<AnyElement> = self.bubbles.iter().enumerate().map(|(i, b)| self.bubble(b, &p, i)).collect();
        col = col.children(bubbles);
        if self.plan.is_some() {
            let run = cx.listener(|this: &mut Self, _: &ClickEvent, window, cx| {
                if let Some(ops) = this.plan.take() {
                    crate::chat::confirm_ops(ops, this.files.clone(), this.folder.clone(), window, cx);
                }
                cx.notify();
            });
            let drop = cx.listener(|this: &mut Self, _: &ClickEvent, _: &mut Window, cx| {
                this.plan = None;
                cx.notify();
            });
            col = col.child(
                h_flex()
                    .gap_2()
                    .justify_end()
                    .child(
                        div().id("chat-plan-yes").px_3().py_1().rounded(px(8.)).bg(p.accent).text_color(p.accent_text).text_sm().cursor_pointer().child(crate::t!("Çalıştır")).on_click(run),
                    )
                    .child(
                        div().id("chat-plan-no").px_3().py_1().rounded(px(8.)).bg(p.hover).text_color(p.text).text_sm().cursor_pointer().child(crate::t!("Vazgeç")).on_click(drop),
                    ),
            );
        }
        col.child(
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(div().flex_1().min_w_0().child(crate::design::fields::input(&self.input)))
                .child({
                    let send = cx.listener(|this: &mut Self, _: &ClickEvent, window, cx| this.send(window, cx));
                    div()
                        .id("chat-send")
                        .px_3()
                        .py_1()
                        .rounded(px(8.))
                        .bg(p.accent)
                        .text_color(p.accent_text)
                        .text_sm()
                        .cursor_pointer()
                        .child(crate::t!("Sor"))
                        .on_click(send)
                }),
        )
    }
}
