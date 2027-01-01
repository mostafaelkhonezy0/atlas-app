//! Settings → Files › Paylaşılan klasör: the one folder the program keeps the same on more than one machine.
//!
//! The page holds the four things the run needs (the folder, the share code that carries the key, the server, the switch) and one
//! button that runs it now. The work itself is `share_folder` over the engine in `rf-sync`; this file only collects the choices and
//! says what the last run did. Nothing here is Windows-only.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::*;
use rf_ui::tokens::{space, typography};
use rf_ui::{FluentBuilder as _, h_flex, v_flex};

use crate::settings::{self, Settings};
use crate::t;
use crate::theme::Palette;

/// Where the phone's app is always downloaded from: the one release every build keeps up to date, under a fixed name, so the
/// button on this page never points at a build that has gone.
pub(crate) const APK_URL: &str = "https://github.com/mostafaelkhonezy0/freezer-app/releases/download/latest/Freezer.apk";

/// What the page knows between two draws: a run going on, and what the last one said (a word and whether it is a problem).
struct State {
    busy: bool,
    note: Option<(String, bool)>,
    /// The machines the folder has seen, as the last run found them.
    devices: Vec<crate::share_folder::DeviceRow>,
}
impl Global for State {}

fn state(cx: &mut App) -> &mut State {
    if !cx.has_global::<State>() {
        cx.set_global(State { busy: false, note: None, devices: Vec::new() });
    }
    cx.global_mut::<State>()
}

/// A word from elsewhere in the program (the right-click row that copies into the folder) for the page's last line.
pub(crate) fn note(text: String, bad: bool, cx: &mut App) {
    let st = state(cx);
    st.note = Some((text, bad));
    cx.refresh_windows();
}

/// One run going on in the background: `true` while it does (the switch on starts it, the button asks for one).
static RUNNING: AtomicBool = AtomicBool::new(false);
/// The automatic runs' loop: one per program, kept while the switch is on.
static LOOP: AtomicBool = AtomicBool::new(false);

/// How often the switch on reads the folder and the server, seconds. A person's own change reaches the other machine within this,
/// and a big file is still one run at a time.
const EVERY: u64 = 20;

/// The words for a run's result: what it did, or that there was nothing to do.
fn said(r: Result<rf_sync::Outcome, String>) -> (String, bool) {
    match r {
        Ok(o) if o.total() == 0 => (t!("İki taraf da aynı: yapılacak bir şey yok").to_string(), false),
        Ok(o) => (
            t!("{up} dosya gönderildi, {down} alındı, {gone} silindi, {clash} çakışma")
                .replace("{up}", &o.sent.to_string())
                .replace("{down}", &o.taken.to_string())
                .replace("{gone}", &o.removed.to_string())
                .replace("{clash}", &o.conflicts.to_string()),
            o.conflicts > 0,
        ),
        Err(e) => (e, true),
    }
}

/// Runs the shared folder once, off the window's thread, and writes what it found on the page.
fn run_once(cx: &mut App) {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    {
        let st = state(cx);
        st.busy = true;
        st.note = Some((t!("Eşitleniyor…").to_string(), false));
    }
    cx.refresh_windows();
    let s = cx.global::<Settings>().clone();
    cx.spawn(async move |cx| {
        let (r, devices) = cx
            .background_spawn(async move {
                let out = crate::share_folder::sync_now(&s).map_err(|e| format!("{e:#}"));
                let devices = crate::share_folder::devices(&s).unwrap_or_default();
                (out, devices)
            })
            .await;
        RUNNING.store(false, Ordering::SeqCst);
        cx.update(|cx| {
            let st = cx.global_mut::<State>();
            st.busy = false;
            st.note = Some(said(r));
            st.devices = devices;
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Starts the shared folder's own loop at start-up: a folder that only syncs while its page is on screen is not a synced folder,
/// so the switch being on is enough (see `ensure_loop`, which keeps one loop for the whole program).
pub(crate) fn start_loop(cx: &mut App) {
    ensure_loop(cx);
}

/// The switch on: reads the folder and the server now and then, until the switch goes off (or the program does).
fn ensure_loop(cx: &mut App) {
    if !cx.global::<Settings>().share_on || LOOP.swap(true, Ordering::SeqCst) {
        return;
    }
    cx.spawn(async move |cx| {
        loop {
            let s = cx.update(|cx| cx.global::<Settings>().clone());
            // (a switch that went off, or a folder or code taken away: nothing to sync)
            if !s.share_on || s.share_code.trim().is_empty() || s.share_root.trim().is_empty() {
                break;
            }
            if !RUNNING.swap(true, Ordering::SeqCst) {
                cx.update(|cx| {
                    state(cx).busy = true;
                    cx.refresh_windows();
                });
                let s2 = s.clone();
                let (r, devices) = cx
                    .background_spawn(async move {
                        let out = crate::share_folder::sync_now(&s2).map_err(|e| format!("{e:#}"));
                        let devices = crate::share_folder::devices(&s2).unwrap_or_default();
                        (out, devices)
                    })
                    .await;
                RUNNING.store(false, Ordering::SeqCst);
                cx.update(|cx| {
                    let st = cx.global_mut::<State>();
                    st.busy = false;
                    st.note = Some(said(r));
                    st.devices = devices;
                    cx.refresh_windows();
                });
            }
            cx.background_executor().timer(Duration::from_secs(EVERY)).await;
        }
        LOOP.store(false, Ordering::SeqCst);
    })
    .detach();
}

/// A moment as the hour and the minute it happened, in this machine's own time.
fn clock(ms: i64) -> String {
    use chrono::TimeZone as _;
    match chrono::Local.timestamp_millis_opt(ms).single() {
        Some(t) => t.format("%H:%M").to_string(),
        None => String::new(),
    }
}

/// Asks the system for the folder to share (the same picker the organizer uses) and keeps it in the settings.
fn pick_folder(cx: &mut App) {
    let (tx, rx) = futures::channel::oneshot::channel::<Option<std::path::PathBuf>>();
    let title = t!("Paylaşılacak klasörü seçin");
    rf_win::sta::run(move |owner| {
        let _ = tx.send(rf_win::dialogs::pick(owner, title, rf_win::dialogs::Pick::Folder));
    });
    cx.spawn(async move |cx| {
        let Ok(Some(path)) = rx.await else { return };
        let path = path.to_string_lossy().into_owned();
        cx.update(|cx| {
            crate::settings::update(cx, |s| s.share_root = path);
            cx.refresh_windows();
        });
    })
    .detach();
}

/// A heading over a group of rows (the page's own name is not repeated: the title above it says it).
fn heading(p: &Palette, title: &str) -> AnyElement {
    typography::LABEL.apply(div()).pt_5().pb(space::XS).text_color(p.text).child(title.to_string()).into_any_element()
}

/// The quiet line under the rows: what the server never sees.
fn footnote(p: &Palette, text: &str) -> AnyElement {
    div().pt_3().text_xs().text_color(p.text_tertiary).child(text.to_string()).into_any_element()
}

/// The page's rows, in the order a person sets it up: the folder, the code that makes it the same folder on another machine, the
/// server, then the switch and the button that runs it.
pub(crate) fn page(p: &Palette, s: &Settings, cx: &mut App) -> Vec<AnyElement> {
    if s.share_on {
        ensure_loop(cx);
    }
    let mut out = Vec::new();
    let code = s.share_code.trim().to_string();
    let root = s.share_root.trim().to_string();
    let server = s.share_server.trim().to_string();

    // 1. the folder
    let line = if root.is_empty() { t!("Henüz seçilmedi").to_string() } else { root.clone() };
    let pick = crate::design::button::text("share-pick", t!("Seç…"), false, true, p)
        .on_click(|_, _, cx| pick_folder(cx))
        .into_any_element();
    out.push(crate::design::surface::settings_row(p, t!("Paylaşılacak klasör").to_string(), line, vec![pick]));

    // 2. the share code: the key, carried by hand to the other machine
    let line = if code.is_empty() {
        t!("Kod yok: “Yeni kod” ile bu klasör için bir kod oluşturun").to_string()
    } else {
        code.clone()
    };
    let copy_code = code.clone();
    let copy = crate::design::button::text("share-copy", t!("Kopyala"), false, !code.is_empty(), p)
        .on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(copy_code.clone()));
            state(cx).note = Some((t!("Paylaşım kodu kopyalandı").to_string(), false));
            cx.refresh_windows();
        })
        .into_any_element();
    let fresh = crate::design::button::text("share-new", t!("Yeni kod"), false, true, p)
        .on_click(|_, window, cx| {
            // (a new code is a new folder on the server: what the old code carried is not opened by it)
            let ask = crate::prompt::ask(
                t!("Yeni paylaşım kodu"),
                t!("Kod değişince bu klasör yeni bir paylaşım olur: eski kodla bağlanmış cihazlar bu klasörü görmez. Yeni bir kod oluşturulsun mu?").to_string(),
                window,
                cx,
            );
            cx.spawn(async move |cx| {
                if !matches!(ask.await, Ok(true)) {
                    return;
                }
                if let Ok(code) = crate::share_folder::new_share_code() {
                    cx.update(|cx| {
                        crate::settings::update(cx, |s| s.share_code = code);
                        cx.refresh_windows();
                    });
                }
            })
            .detach();
        })
        .into_any_element();
    out.push(crate::design::surface::settings_row(p, t!("Paylaşım kodu").to_string(), line, vec![copy, fresh]));

    // the picture a phone's camera reads, and the code beside it: straight under the code, where a person looks for it
    // (Mohamed, 2026-01-01: the desktop shows the QR, the phone scans it)
    crate::pair::ensure_open(cx);
    out.push(crate::pair::panel(p, s, cx));

    // 3. the server the two machines meet on
    let line = if server.is_empty() {
        format!("{} ({})", crate::share_folder::DEFAULT_SERVER, t!("varsayılan"))
    } else {
        server.clone()
    };
    let edit = crate::design::button::text("share-server", t!("Değiştir"), false, true, p)
        .on_click(move |_, window, cx| {
            let now = cx.global::<Settings>().share_server.clone();
            let buttons = vec![
                crate::prompt::Button::new(t!("Kaydet"), crate::prompt::Kind::Primary, |text, _, cx| {
                    let url = text.unwrap_or_default().trim().to_string();
                    // (empty is the address the program ships with)
                    crate::settings::update(cx, |s| s.share_server = url);
                    Ok(())
                }),
                crate::prompt::Button::cancel(),
            ];
            crate::prompt::show(
                t!("Sunucu"),
                Some(t!("İki makinenin buluştuğu adres. Boş bırakılırsa Freezer'ın kendi adresi kullanılır.").to_string()),
                Some((now, crate::share_folder::DEFAULT_SERVER.to_string())),
                buttons,
                window,
                cx,
            );
        })
        .into_any_element();
    out.push(crate::design::surface::settings_row(p, t!("Sunucu").to_string(), line, vec![edit]));

    // 4. the switch
    let on = s.share_on;
    let toggle = crate::settings_view::switch("share-on", p, on, move |_, cx| {
        crate::settings::update(cx, |s| s.share_on = !on);
        if !on {
            ensure_loop(cx);
        }
    });
    let line = if on {
        t!("Açık: değişiklikler kendiliğinden gönderilir ve alınır").to_string()
    } else {
        t!("Kapalı: klasör yalnızca elle eşitlenir").to_string()
    };
    out.push(crate::design::surface::settings_row(p, t!("Eşitleme").to_string(), line, vec![toggle]));

    // 5. one run now, and what the last one did
    let (busy, note) = if cx.has_global::<State>() {
        let st = cx.global::<State>();
        (st.busy, st.note.clone())
    } else {
        (false, None)
    };
    let line = match note {
        Some((word, _)) => word,
        None => t!("Henüz eşitlenmedi").to_string(),
    };
    let run = crate::design::button::text("share-run", if busy { t!("Eşitleniyor…") } else { t!("Şimdi eşitle") }, true, !busy, p)
        .on_click(|_, _, cx| run_once(cx))
        .into_any_element();
    out.push(crate::design::surface::settings_row(p, t!("Elle eşitle").to_string(), line, vec![run]));

    // 5a. the phone: the same folder on Android, from the one release every build keeps up to date (a fixed address, so the
    // button never points at a build that has gone)
    let apk = crate::design::button::text("share-apk", "APK", false, true, p)
        .on_click(|_, _, _| crate::settings_view::open_url(APK_URL))
        .into_any_element();
    out.push(crate::design::surface::settings_row(
        p,
        t!("Telefonda Freezer").to_string(),
        t!("Aynı klasör telefonda da açılır: Android uygulaması").to_string(),
        vec![apk],
    ));

    // 5b. the machines this folder has seen, from the server's own index: how much each holds and when it last wrote
    let devices = if cx.has_global::<State>() { cx.global::<State>().devices.clone() } else { Vec::new() };
    out.push(heading(p, t!("Cihazlar")));
    if devices.is_empty() {
        out.push(footnote(p, t!("Henüz eşitlenmedi")));
    } else {
        for d in &devices {
            let title = if d.mine { crate::pair::device_name() } else { d.id.chars().take(8).collect::<String>() };
            let line = format!("{} {} · {}", d.files, t!("dosya"), clock(d.last_written));
            out.push(crate::design::surface::settings_row(p, title, line, Vec::new()));
        }
    }

    // 6. adding a device: the picture a phone reads, the same code by hand, and the machines on this network
    // the picture a phone reads and the code beside it stand on this page as part of it: pairing is the shared folder's own
    // business, not a Settings page's (Mohamed, 2026-12-31)
    // what the server is allowed to know, in one line: it is the promise the whole design keeps
    out.push(
        h_flex()
            .pt_2()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(footnote(
                        p,
                        t!("Dosyalar yola çıkmadan bu cihazda şifrelenir; sunucu yalnızca şifreli kutuları ve anlamsız kimlikleri görür, dosya adlarını görmez. Anahtar paylaşım kodundadır, sunucuda durmaz."),
                    ))
                    .child(footnote(p, t!("Aynı kod, aynı klasör: kodu diğer makinede aynı yere yazın, iki taraf kendiliğinden buluşur."))),
            )
            .into_any_element(),
    );
    out
}
