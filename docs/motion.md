# Motion - one curve, no overshoot

Mohamed, 2026-12-28: "كل الحركات في البرنامج تبقى من `--motion` بس" and "شيل خالص الاوفيشوت ... مفيش overshoot نهائي". The
design system's curve is `.3s cubic-bezier(.4, 0, .2, 1)` (`design/switch.rs::ease`), and nothing in Atlas springs past its
target, bounces, or grows when pressed.

This page is the inventory of every place that still moves, and what each one has to become. The rule is applied in two
commits: the plain easing curves first (done), then the dock's springs and bursts, each with the tests that hold them.

## What is already the one motion

| where | how it moves |
| --- | --- |
| `design/switch.rs` | the knob's travel and the track's colour: 300 ms on `ease` (`cubic-bezier(.4, 0, .2, 1)`), no widening while held |
| `rf_ui::motion::fade` | ease-out cubic, used by every opacity and every control that slides between two positions |
| `rf_ui::motion::reveal_remaining` | a critically damped reveal that settles without passing its target (the dock's auto-hide slide) |
| `convert_ring.rs` | the slices grow and lift on `ease_out_cubic`; the back-easing curve is **deleted** (2026-12-28) |

## What still overshoots (the work left)

| where | today | what it becomes |
| --- | --- | --- |
| `dock/start_button.rs:67,86` | `HOVER_SCALE` 1.08 and `OVERSHOOT` 1.16 with a two-phase release (`RELEASE_UP_MS` + `RELEASE_SETTLE_MS`), spread past `SPREAD_OVERSHOOT` | one phase: the press shrinks to `PRESS_SCALE`, the release comes back to 1 and stops, on `ease`; the spread returns without passing its place. The tests that assert the burst's shape (`RELEASE_MS`, the peak above 1) go with it |
| `dock/cc_model.rs:50` | `UNFOLD_BOUNCE` 0.25 on `Spring::new(UNFOLD_MS, ...)`: a Control Centre detail passes its open size | `Spring::new(UNFOLD_MS, 0.0)` - critically damped - and the test that expects it to pass 1 on the way changes to "settles on 1, never above" |
| `dock/plan.rs:614` | `LIVELY_BOUNCE` 0.45 for the dock's own springs | 0.0, and the setting that turns it on ("Canlı animasyonlar") either goes or keeps only the duration |
| `dock/hyperisland/mod.rs:526` | `grow::RESIZE_BOUNCE` on the panel's resize spring | 0.0 |
| `shell/switcher/plate.rs:65,70` | `BOUNCE` on the switcher's plate | 0.0 |
| `dock/feedback.rs:23` | `BOUNCE_PEAK` 10 / `BOUNCE_PEAK_2` 4: an app that starts bounces its icon twice | the icon stays still and the pulsing mark under it carries the state - a bounce is an overshoot by another name |

Each row is one commit: the constant to 0 (or the phase removed), the test that asserted the overshoot rewritten to assert it
never passes the target, and `check-ds.sh` run before the push.

## How to check it without a compiler

There is no Windows compiler in this environment (`cargo check` is killed on the `windows` crate). The build is the GitHub
Actions runner, and while Actions is stopped every change here is verified by reading, by `scripts/check.sh` (syntax) and by
the static guard. Nothing on this page is claimed as built until a run is green.
