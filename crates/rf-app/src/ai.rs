//! The AI features' one key: the Gemini API key the user saves, kept for this Windows account alone (`rf_win::dpapi`), and the one
//! request that says whether it works. Nothing AI runs without it, and nothing is sent anywhere until the user saves one here.

use gpui::{App, Window};

use crate::settings::Settings;

/// The key as it was typed, or None when there is none (or this account cannot read it back).
pub fn key(cx: &App) -> Option<String> {
    let stored = cx.global::<Settings>().ai_gemini_key.clone();
    if stored.is_empty() {
        return None;
    }
    let blob = hex_decode(&stored)?;
    let plain = rf_win::dpapi::unprotect(&blob).ok()?;
    String::from_utf8(plain).ok().map(|k| k.trim().to_string()).filter(|k| !k.is_empty())
}

/// Whether the AI features are on: a key is saved, and it reads back on this account.
pub fn enabled(cx: &App) -> bool {
    key(cx).is_some()
}

/// Saves `plain` (empty: removes the key). It is encrypted before it is written, so the settings file never holds it.
pub fn set(cx: &mut App, plain: &str) {
    let plain = plain.trim();
    let stored = if plain.is_empty() {
        String::new()
    } else {
        match rf_win::dpapi::protect(plain.as_bytes()) {
            Ok(blob) => hex_encode(&blob),
            Err(e) => {
                log::warn!("ai: the key could not be kept: {e:#}");
                String::new()
            }
        }
    };
    crate::settings::update(cx, |s| s.ai_gemini_key = stored);
}

/// Asks Gemini for its list of models with `key`: the one request that says whether the key works, and what it can reach. Blocking,
/// one short request: the dialog's button runs it where it stands.
pub fn test_key(key: &str) -> Result<String, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err(crate::t!("Önce bir anahtar yazın").to_string());
    }
    let url = "https://generativelanguage.googleapis.com/v1beta/models";
    let agent = crate::addons::agent_with(std::time::Duration::from_secs(20), url);
    let resp = agent.get(url).header("x-goog-api-key", key).call().map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    let mut body = String::new();
    {
        use std::io::Read as _;
        resp.into_body().into_reader().take(1 << 20).read_to_string(&mut body).map_err(|e| e.to_string())?;
    }
    if status != 200 {
        // (Gemini's own answer says why: a wrong key, a key with the API not enabled, a quota)
        return Err(said_in(&body).unwrap_or_else(|| format!("HTTP {status}")));
    }
    let models = body.matches("\"name\"").count();
    Ok(crate::t!("Anahtar çalışıyor: Gemini {n} model veriyor").replace("{n}", &models.to_string()))
}

/// The `message` of a Google error answer, when it has one.
fn said_in(body: &str) -> Option<String> {
    let at = body.find("\"message\"")?;
    let rest = &body[at + 9..];
    let start = rest.find('"')? + 1;
    let end = start + rest[start..].find('"')?;
    Some(rest[start..end].to_string())
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if text.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    let bytes = text.as_bytes();
    for pair in bytes.chunks(2) {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
    }
    Some(out)
}

/// The dialog that sets the key: the key as it stands, a button that checks it against Gemini, one that saves it, one that removes
/// it. Nothing is sent anywhere by saving: the check is the only request, and it goes only when the button is pressed.
pub fn open_key_dialog(window: &mut Window, cx: &mut App) {
    use crate::prompt::{Button, Kind};
    let current = key(cx).unwrap_or_default();
    let message = if current.is_empty() {
        crate::t!("Anahtar yok: yapay zekâ özellikleri kapalı. Anahtar bu Windows hesabı için şifrelenerek saklanır ve hiçbir yere gönderilmez.").to_string()
    } else {
        crate::t!("Bir anahtar kayıtlı. Yeni bir anahtar yazıp Kaydet'e basabilirsiniz.").to_string()
    };
    let test = Button::new(crate::t!("Anahtarı sına"), Kind::Normal, |value, _, _| {
        // (both answers keep the dialog open, so the answer stands under the box: a good one is worth reading too)
        match test_key(&value.unwrap_or_default()) {
            Ok(said) => Err(said),
            Err(e) => Err(e),
        }
    });
    let save = Button::new(crate::t!("Kaydet"), Kind::Primary, |value, _, cx| {
        set(cx, &value.unwrap_or_default());
        Ok(())
    });
    let remove = Button::new(crate::t!("Kaldır"), Kind::Normal, |_, _, cx| {
        set(cx, "");
        Ok(())
    });
    crate::prompt::show(
        crate::t!("Gemini API anahtarı"),
        Some(message),
        Some((crate::t!("API anahtarını buraya yapıştırın").to_string(), current)),
        vec![test, save, remove, Button::cancel()],
        window,
        cx,
    );
}
