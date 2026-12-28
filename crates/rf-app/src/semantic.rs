//! Searching by meaning: the file names of the drives, embedded once with Gemini's embedding model, kept beside the settings, and a
//! search that compares what was typed with them. It is off until the user saves a key and turns the switch on; the names and the
//! words typed are the only things that go to Gemini, and only while it is on.

use std::io::Read as _;
use std::path::PathBuf;

use gpui::{App, Window};
use serde_json::{Value, json};

/// Gemini's embedding model, and the width it answers with.
// gemini-embedding-001: text-embedding-004 is retired ("not found for API version v1beta" on
// 2026-12-28). It answers with 3072 numbers, so every request asks for the 768 the store keeps.
const MODEL: &str = "gemini-embedding-001";
const DIM: usize = 768;
/// How many texts one request carries.
const BATCH: usize = 100;
/// The most names one index holds (a big drive's whole index is far more than one key would pay for).
pub const MAX_FILES: usize = 20_000;

/// Where the embeddings are kept: beside the settings, for this user alone.
pub fn store_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("atlas").join("semantic.bin")
}

/// The words of a path that are worth embedding: its name, and the folder it is in.
fn text_of(path: &std::path::Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let folder = path.parent().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if folder.is_empty() { name } else { format!("{name} ({folder})") }
}

/// The embeddings of `texts`, a batch of [`BATCH`] to a request.
pub fn embed(texts: &[String], key: &str) -> Result<Vec<Vec<f32>>, String> {
    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{MODEL}:batchEmbedContents");
    let agent = crate::addons::agent_with(std::time::Duration::from_secs(120), &url);
    let mut out: Vec<Vec<f32>> = Vec::with_capacity(texts.len());
    for chunk in texts.chunks(BATCH) {
        let requests: Vec<Value> = chunk.iter().map(|t| json!({"model": format!("models/{MODEL}"), "content": {"parts": [{"text": t}]}, "outputDimensionality": DIM})).collect();
        let body = json!({ "requests": requests }).to_string();
        let resp = agent.post(&url).header("x-goog-api-key", key).header("content-type", "application/json").send(body.as_str()).map_err(|e| e.to_string())?;
        let status = resp.status().as_u16();
        let mut answer = String::new();
        resp.into_body().into_reader().take(32 << 20).read_to_string(&mut answer).map_err(|e| e.to_string())?;
        if status != 200 {
            return Err(said_in(&answer).unwrap_or_else(|| format!("HTTP {status}")));
        }
        let parsed: Value = serde_json::from_str(&answer).map_err(|e| format!("Gemini's answer did not read: {e}"))?;
        let list = parsed.get("embeddings").and_then(Value::as_array).ok_or("Gemini's answer had no embeddings")?;
        for e in list {
            let values = e.get("values").and_then(Value::as_array).ok_or("an embedding had no values")?;
            out.push(values.iter().map(|v| v.as_f64().unwrap_or(0.) as f32).collect());
        }
    }
    Ok(out)
}

/// The `message` of a Google error answer.
pub(crate) fn said_in(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    v.get("error")?.get("message")?.as_str().map(str::to_string)
}

/// One embedded name: the path, the scale its bytes were cut to, and the bytes.
struct Row {
    path: PathBuf,
    scale: f32,
    v: Vec<i8>,
}

/// The stored embeddings of the names.
pub struct Store {
    rows: Vec<Row>,
}

impl Store {
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Reads what was kept (nothing when there is no file yet).
    pub fn load() -> Store {
        let rows = std::fs::read(store_path()).map(|bytes| read_rows(&bytes)).unwrap_or_default();
        Store { rows }
    }

    fn save(&self) -> std::io::Result<()> {
        let path = store_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut out = Vec::with_capacity(16 + self.rows.len() * (DIM + 8));
        out.extend_from_slice(b"ATLSEM01");
        out.extend_from_slice(&(self.rows.len() as u32).to_le_bytes());
        out.extend_from_slice(&(DIM as u32).to_le_bytes());
        for r in &self.rows {
            let p = r.path.to_string_lossy();
            let bytes = p.as_bytes();
            out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            out.extend_from_slice(bytes);
            out.extend_from_slice(&r.scale.to_le_bytes());
            for &b in &r.v {
                out.push(b as u8);
            }
        }
        // (written beside and moved over: a search reads it while a build writes it)
        let tmp = path.with_extension("bin.tmp");
        std::fs::write(&tmp, &out)?;
        std::fs::rename(&tmp, &path)
    }
}

fn read_rows(bytes: &[u8]) -> Vec<Row> {
    if bytes.len() < 16 || &bytes[..8] != b"ATLSEM01" {
        return Vec::new();
    }
    let count = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let dim = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    let mut at = 16;
    let mut rows = Vec::with_capacity(count);
    for _ in 0..count {
        if at + 4 > bytes.len() {
            break;
        }
        let len = u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize;
        at += 4;
        if at + len + 4 + dim > bytes.len() {
            break;
        }
        let path = String::from_utf8_lossy(&bytes[at..at + len]).into_owned();
        at += len;
        let scale = f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        at += 4;
        let v: Vec<i8> = bytes[at..at + dim].iter().map(|&b| b as i8).collect();
        at += dim;
        rows.push(Row { path: PathBuf::from(path), scale, v });
    }
    rows
}

/// Embeds `names` (up to [`MAX_FILES`]) a batch at a time and writes them: what the semantic search reads. `done` is told the count
/// after every batch, so a caller can say how far it got. Blocking: run it off the UI thread.
pub fn build(names: Vec<PathBuf>, key: &str, done: &(dyn Fn(usize) + Sync)) -> Result<usize, String> {
    let mut store = Store::load();
    // A name that has left the disk is not an answer, so the rows are checked against the disk first (once, on this thread). What
    // the store holds is then the truth about the index, and the room that is left is what the new names may take.
    let before = store.rows.len();
    store.rows.retain(|r| r.path.exists());
    if store.rows.len() != before {
        log::info!("semantic: {} names that have gone were dropped", before - store.rows.len());
        store.save().map_err(|e| format!("the embeddings could not be kept: {e}"))?;
    }
    let mut have: std::collections::HashSet<String> = store.rows.iter().map(|r| r.path.to_string_lossy().to_lowercase()).collect();
    let room = MAX_FILES.saturating_sub(store.rows.len());
    if room == 0 {
        log::info!("semantic: the index is full ({MAX_FILES} names), nothing new to add");
        return Ok(0);
    }
    let todo: Vec<PathBuf> = names.into_iter().filter(|p| !have.contains(&p.to_string_lossy().to_lowercase()) && p.exists()).take(room).collect();
    let mut built = 0usize;
    for chunk in todo.chunks(BATCH) {
        let texts: Vec<String> = chunk.iter().map(|p| text_of(p)).collect();
        let vectors = embed(&texts, key)?;
        for (path, vector) in chunk.iter().zip(vectors) {
            let scale = vector.iter().fold(0f32, |m, v| m.max(v.abs())).max(1e-6) / 127.0;
            let v: Vec<i8> = vector.iter().map(|x| (x / scale).round().clamp(-127., 127.) as i8).collect();
            have.insert(path.to_string_lossy().to_lowercase());
            store.rows.push(Row { path: path.clone(), scale, v });
            built += 1;
        }
        store.save().map_err(|e| format!("the embeddings could not be kept: {e}"))?;
        done(built);
    }
    Ok(built)
}

/// The names whose meaning is nearest to `query`, best first, at most `limit`. `None` when there is no index to look in yet.
pub fn search(query: &str, key: &str, limit: usize) -> Option<Vec<PathBuf>> {
    let store = Store::load();
    if store.rows.is_empty() {
        return None;
    }
    let vector = embed(&[query.to_string()], key).ok()?.into_iter().next()?;
    let q = normalise(&vector);
    let mut scored: Vec<(f32, &PathBuf)> = store.rows.iter().map(|r| (cosine(&q, r), &r.path)).collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    // (a meaning that is not there is not a match: the nearest of a thousand names is always "near")
    Some(scored.into_iter().filter(|(score, _)| *score > 0.55).take(limit).map(|(_, p)| p.clone()).collect())
}

fn normalise(v: &[f32]) -> Vec<f32> {
    let len = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    v.iter().map(|x| x / len).collect()
}

fn cosine(q: &[f32], r: &Row) -> f32 {
    // (the stored bytes carry their own scale: the vector comes back as it was before it was cut)
    let mut dot = 0f32;
    for (a, &b) in q.iter().zip(r.v.iter()) {
        dot += a * (b as f32 * r.scale);
    }
    dot
}

/// Embeds the names of every indexed drive in the background, saying so first: the names are the one thing that leaves the PC for
/// this feature, and only while the switch is on. The file is written after every batch, so a search can use what is ready.
pub fn start_build(window: &mut Window, cx: &mut App) {
    let Some(key) = crate::ai::key(cx) else {
        crate::prompt::notice(crate::t!("Anahtar yok"), crate::t!("Anlamla arama için önce bir Gemini anahtarı kaydedin.").to_string(), window, cx);
        return;
    };
    let mut names: Vec<PathBuf> = Vec::new();
    for (root, state, _, _) in rf_win::indexer::status() {
        if state != rf_win::indexer::State::Ready {
            continue;
        }
        if let Some(found) = rf_win::indexer::sample_paths(&root, MAX_FILES.saturating_sub(names.len())) {
            names.extend(found);
        }
        if names.len() >= MAX_FILES {
            break;
        }
    }
    let count = names.len();
    std::thread::Builder::new()
        .name("atlas-semantic".into())
        .spawn(move || match build(names, &key, &|n| log::info!("semantic: {n} names embedded")) {
            Ok(n) => log::info!("semantic: {n} names embedded, done"),
            Err(e) => log::warn!("semantic: {e}"),
        })
        .ok();
    let said = crate::t!("{n} dosya adı arka planda hazırlanıyor; bitince arama anlamı da kullanır.").replace("{n}", &count.to_string());
    crate::prompt::notice(crate::t!("Anlam için hazırlanıyor"), said, window, cx);
}
