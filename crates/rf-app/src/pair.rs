//! Adding a device to the shared folder: the picture a phone's camera reads, the same code for a machine that is typed into, and the
//! machines already on this network.
//!
//! WHY the code is not in what goes over the network: the share code carries the key, so a broadcast that carried it would hand the
//! folder to every machine on the Wi-Fi. The look for a device says only "this device, with this name"; pairing still needs the code,
//! which travels by camera or by hand.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::*;
use rf_ui::tokens::space;
use rf_ui::{FluentBuilder as _, h_flex, v_flex};

use crate::settings::Settings;
use crate::t;
use crate::theme::Palette;

/// The port another machine's look for a device reaches: one broadcast, one answer, no server and no account.
const PORT: u16 = 47823;
/// What a look says, and what an answer says. The version is the number after the word.
const ASK: &str = "FREEZER-PAIR 1";
const HEARD: &str = "FREEZER-PAIR 2";

/// A machine on this network that answered.
#[derive(Clone, Debug, PartialEq)]
pub struct Peer {
    pub id: String,
    pub name: String,
    pub addr: String,
}

static PEERS: Mutex<Vec<Peer>> = Mutex::new(Vec::new());
/// The panel is open: it stays open while the person walks to the phone.
static OPEN: AtomicBool = AtomicBool::new(false);
/// One answering thread per program, whatever the panel does.
static LISTENING: AtomicBool = AtomicBool::new(false);

fn peers() -> std::sync::MutexGuard<'static, Vec<Peer>> {
    PEERS.lock().unwrap_or_else(|p| p.into_inner())
}

/// This machine's name, as the other machine shows it.
pub fn device_name() -> String {
    if let Ok(name) = std::env::var("COMPUTERNAME") {
        let name = name.trim().to_string();
        if !name.is_empty() {
            return name;
        }
    }
    if let Ok(name) = std::fs::read_to_string("/etc/hostname") {
        let name = name.trim().to_string();
        if !name.is_empty() {
            return name;
        }
    }
    "Freezer".to_string()
}

pub fn is_open() -> bool {
    OPEN.load(Ordering::SeqCst)
}

/// Opens the panel without a click, for the page that carries it: the shared folder's own page shows the picture a phone reads
/// and the code beside it as part of itself (Mohamed, 2026-12-31: "the QR and the code are on the computer, in the shared folder
/// itself, not in Settings"), so the machines around it are looked for the first time that page is drawn.
pub fn ensure_open(_cx: &mut App) {
    if !OPEN.swap(true, Ordering::SeqCst) {
        listen();
        scan();
    }
}

/// Opens the panel and looks for the machines around it.
pub fn open(cx: &mut App) {
    OPEN.store(true, Ordering::SeqCst);
    listen();
    scan();
    // the answers arrive on their own thread: the panel is redrawn for a few seconds so they appear as they come
    cx.spawn(async move |cx| {
        for _ in 0..12 {
            cx.background_executor().timer(Duration::from_millis(900)).await;
            if !is_open() {
                break;
            }
            cx.update(|cx| cx.refresh_windows());
        }
    })
    .detach();
    cx.refresh_windows();
}

pub fn close(cx: &mut App) {
    OPEN.store(false, Ordering::SeqCst);
    cx.refresh_windows();
}

/// Answers another machine's look with this device's name. The code is never in the answer.
pub fn listen() {
    if LISTENING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let Ok(sock) = std::net::UdpSocket::bind(("0.0.0.0", PORT)) else {
            LISTENING.store(false, Ordering::SeqCst);
            return;
        };
        let mut buf = [0u8; 256];
        loop {
            let Ok((n, from)) = sock.recv_from(&mut buf) else { continue };
            let text = String::from_utf8_lossy(&buf[..n]).into_owned();
            if text.starts_with(ASK) {
                let answer = format!("{HEARD} {} {}", crate::share_folder::device_id(), device_name());
                let _ = sock.send_to(answer.as_bytes(), from);
            }
        }
    });
}

/// Asks the network who else is here, and keeps whoever answers within the second.
pub fn scan() {
    std::thread::spawn(|| {
        let Ok(sock) = std::net::UdpSocket::bind(("0.0.0.0", 0)) else { return };
        let _ = sock.set_broadcast(true);
        let _ = sock.set_read_timeout(Some(Duration::from_millis(300)));
        let ask = format!("{ASK} {} {}", crate::share_folder::device_id(), device_name());
        let _ = sock.send_to(ask.as_bytes(), ("255.255.255.255", PORT));
        let mut buf = [0u8; 256];
        let mut found: Vec<Peer> = Vec::new();
        let until = std::time::Instant::now() + Duration::from_millis(1400);
        while std::time::Instant::now() < until {
            let Ok((n, from)) = sock.recv_from(&mut buf) else { continue };
            let text = String::from_utf8_lossy(&buf[..n]).into_owned();
            let Some(rest) = text.strip_prefix(HEARD) else { continue };
            let mut parts = rest.trim().splitn(2, ' ');
            let id = parts.next().unwrap_or_default().to_string();
            let name = parts.next().unwrap_or_default().to_string();
            // (this machine answers its own broadcast: it is not a device to pair with)
            if id.is_empty() || id == crate::share_folder::device_id() {
                continue;
            }
            if found.iter().all(|p| p.id != id) {
                found.push(Peer { id, name, addr: from.ip().to_string() });
            }
        }
        *peers() = found;
    });
}

/// The code in groups of four, the way a person reads it out: `7K4Q 92XM 3BZ8`.
pub fn grouped(code: &str) -> String {
    let chars: Vec<char> = code.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    let mut out = String::with_capacity(chars.len() + chars.len() / 4);
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && i % 4 == 0 {
            out.push(' ');
        }
        out.push(*c);
    }
    out
}

/// The picture: the payload as a grid of modules, each one a square of `cell` px.
fn code_picture(p: &Palette, payload: &str, cell: f32) -> AnyElement {
    let Some(modules) = crate::qr::matrix(payload.as_bytes()) else {
        return div().text_xs().text_color(p.text_secondary).child(t!("Kod çok uzun: sunucu adresini kısaltın").to_string()).into_any_element();
    };
    let square = |dark: bool| {
        let d = div().w(px(cell)).h(px(cell)).flex_shrink_0();
        if dark { d.bg(p.text).into_any_element() } else { d.into_any_element() }
    };
    v_flex()
        .bg(p.card_bg)
        .p(px(6.))
        .rounded(px(6.))
        .children(modules.iter().map(|row| h_flex().children(row.iter().map(|&dark| square(dark)))))
        .into_any_element()
}

/// The panel under the page's rows: the picture, the code, and the machines on this network.
pub fn panel(p: &Palette, s: &Settings, _cx: &mut App) -> AnyElement {
    let code = s.share_code.trim().to_string();
    let server = if s.share_server.trim().is_empty() {
        crate::share_folder::DEFAULT_SERVER.to_string()
    } else {
        s.share_server.trim().to_string()
    };
    let mut body = v_flex().w_full().gap(px(8.));
    if code.is_empty() {
        body = body.child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(t!("Önce bir paylaşım kodu oluşturun: kod olmadan eşleşecek bir klasör yok.").to_string()),
        );
    } else {
        let payload = crate::qr::payload(&code, &server, &crate::share_folder::device_id());
        let shown = grouped(&code);
        let to_copy = code.clone();
        let copy = crate::design::button::text("pair-copy", t!("Kodu kopyala"), false, true, p)
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(to_copy.clone()));
            })
            .into_any_element();
        let again = crate::design::button::text("pair-again", t!("Yeniden ara"), false, true, p)
            .on_click(|_, _, cx| {
                scan();
                cx.refresh_windows();
            })
            .into_any_element();
        let found: Vec<Peer> = peers().clone();
        let mut right = v_flex().flex_1().min_w_0().gap(px(4.));
        right = right.child(div().text_color(p.text).child(shown));
        right = right.child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(t!("Telefonda Freezer'ı açıp bu resmi okutun, ya da kodu oraya yazın.").to_string()),
        );
        right = right.child(h_flex().gap(px(8.)).child(copy).child(again));
        right = right.child(
            div()
                .pt_2()
                .text_xs()
                .text_color(p.text_tertiary)
                .child(t!("Ağdaki cihazlar").to_string()),
        );
        if found.is_empty() {
            right = right.child(div().text_xs().text_color(p.text_secondary).child(t!("Aranıyor…").to_string()));
        } else {
            for peer in &found {
                let name = if peer.name.trim().is_empty() { peer.addr.clone() } else { format!("{} — {}", peer.name, peer.addr) };
                right = right.child(div().text_xs().text_color(p.text).child(name));
            }
        }
        body = body.child(h_flex().gap(px(14.)).child(code_picture(p, &payload, 4.0)).child(right));
        body = body.child(div().pt_2().text_xs().text_color(p.text_tertiary).child(
            t!("Kod anahtarı taşır: kodu yalnızca kendi cihazınıza verin. Ağda yalnızca cihazın adı görünür, kod görünmez.").to_string(),
        ));
    }
    let close = crate::design::button::text("pair-close", t!("Kapat"), false, true, p)
        .on_click(|_, _, cx| close(cx))
        .into_any_element();
    let head = crate::design::surface::settings_row(
        p,
        t!("Cihaz ekle").to_string(),
        t!("İkinci makine aynı kodla aynı klasöre bağlanır.").to_string(),
        vec![close],
    );
    v_flex().w_full().gap(space::XS).child(head).child(v_flex().px(px(12.)).pb(px(12.)).child(body)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_reads_in_fours() {
        assert_eq!(grouped("7K4Q92XM3BZ8"), "7K4Q 92XM 3BZ8");
        assert_eq!(grouped("7K4Q-92XM"), "7K4Q 92XM");
        assert_eq!(grouped(""), "");
    }
}
