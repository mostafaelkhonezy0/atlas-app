//! A chat that works on the files: what the user asks for goes to Gemini with the paths they picked, the answer comes back as a plan
//! of operations, and nothing is done until the plan is shown and confirmed. Every operation it runs goes on the undo stack, so one
//! Ctrl+Z takes it back.
//!
//! What it may touch is the list it was given and the folder it was opened on: a plan that names anything else is refused whole.

use std::path::{Path, PathBuf};

use gpui::{App, Window};
use serde_json::{Value, json};

use crate::undo::UndoOp;

/// The model that answers: the small one, since the answer is a short plan of operations.
// The lite model of the day: gemini-2.0-flash answers "no longer available" (2026-12-28), and a pinned
// name is retired every few months, so this asks for whichever lite model Gemini serves now.
const MODEL: &str = "gemini-flash-lite-latest";

/// The models asked in turn when the one before is busy: the same family, the bigger one first. "This model is currently
/// experiencing high demand" is the service being full, not the request being wrong (Mohamed, 2026-12-30), so the answer waits a
/// moment and asks the next model rather than handing the sentence to the person.
const MODELS_BESIDE: &[&str] = &["gemini-flash-latest", "gemini-flash-lite-latest"];

/// How long to wait before asking the same model again: short, and only once.
const RETRY_WAIT_MS: u64 = 700;

/// Whether an answer failed because the service was busy, rather than because the request was refused.
fn busy(answer: &str) -> bool {
    let a = answer.to_ascii_lowercase();
    a.contains("high demand") || a.contains("overloaded") || a.contains("unavailable") || a.contains("429") || a.contains("503")
}

/// What the model is told, and the only shape it may answer in. The language line is there because the rules said nothing about it
/// and the model answered in English whatever was written (Mohamed, 2026-12-29: "it does not speak Arabic").
const RULES: &str = "You are Atlas, a Windows file manager's assistant. Answer with JSON only, no prose, in this shape: \
{\"say\": \"one short sentence for the user\", \"ops\": [ ... ]}. Every op is one of: \
{\"op\":\"rename\",\"path\":\"<a path from the list>\",\"to\":\"<the new name only>\"}, \
{\"op\":\"move\",\"path\":\"<a path from the list>\",\"to\":\"<a folder from the list>\"}, \
{\"op\":\"mkdir\",\"path\":\"<a new folder inside the folder given>\"}, {\"op\":\"delete\",\"path\":\"<a path from the list>\"} (it goes to the Recycle Bin, never away for good). \
Use only the paths given and never invent one. If the request needs nothing done, answer with an empty ops list. \
Write \"say\" in the language the request was written in, exactly as the person would say it. Never answer in English when the \
request is in another language.";

/// Opens the chat for `files` (what the user picked) in `folder`: the instruction, then the plan to confirm.
pub fn open(files: Vec<PathBuf>, folder: PathBuf, window: &mut Window, cx: &mut App) {
    use crate::prompt::{Button, Kind};
    // No key yet: the dialog that sets one, not a notice that says it is missing (Mohamed, 2026-12-29). Saving it there leaves the
    // person one right click from the chat, and nothing is sent anywhere until the check button is pressed.
    let Some(key) = crate::ai::key(cx) else {
        crate::ai::open_key_dialog(window, cx);
        return;
    };
    let context = context_of(&files, &folder);
    let message = crate::t!("{n} dosya seçili. Ne yapılmasını istersiniz?").replace("{n}", &files.len().to_string());
    let go = Button::new(crate::t!("Sor"), Kind::Primary, move |value, window, cx| {
        let said = value.unwrap_or_default();
        if said.trim().is_empty() {
            return Err(crate::t!("Önce ne yapılmasını istediğinizi yazın").to_string());
        }
        match ask(&said, &context, &key) {
            Ok(plan) => {
                confirm(plan, files.clone(), folder.clone(), window, cx);
                Ok(())
            }
            Err(e) => Err(e),
        }
    });
    crate::prompt::show(
        crate::t!("Freezer'a sor"),
        Some(message),
        Some((crate::t!("ör. bu dosyaları tarihe göre klasörle").to_string(), String::new())),
        vec![go, Button::cancel()],
        window,
        cx,
    );
}

/// The paths the model is given: the picked files, and the folder they are in. With nothing picked, the folder's own entries stand
/// in for the picked files, so a right click on the empty part of a folder still says what is in it (Mohamed, 2026-12-29: the chat
/// should see the files, not only the selection).
fn context_of(files: &[PathBuf], folder: &Path) -> String {
    let mut out = format!("folder: {}\nfiles:\n", folder.display());
    if files.is_empty() {
        if let Ok(read) = std::fs::read_dir(folder) {
            for entry in read.flatten().take(200) {
                let path = entry.path();
                let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
                out.push_str(&format!("{}{}\n", path.display(), if is_dir { "/" } else { "" }));
            }
        }
        return out;
    }
    for f in files.iter().take(200) {
        out.push_str(&format!("{}\n", f.display()));
    }
    out
}

/// The plan Gemini answers with, as JSON.
fn ask(instruction: &str, context: &str, key: &str) -> Result<Value, String> {
    // The chosen model, then the ones beside it, and a second try at each after a short wait. A refusal that is not the service
    // being busy (a bad key, a malformed request) comes back at once: asking again would only make the person wait longer.
    let mut last = String::new();
    for model in std::iter::once(&MODEL).chain(MODELS_BESIDE.iter()).copied() {
        for attempt in 0..2 {
            match ask_with(model, instruction, context, key) {
                Ok(v) => return Ok(v),
                Err(e) => {
                    let stop = !busy(&e);
                    last = e;
                    if stop {
                        return Err(last);
                    }
                    if attempt == 0 {
                        std::thread::sleep(std::time::Duration::from_millis(RETRY_WAIT_MS));
                    }
                }
            }
        }
    }
    Err(last)
}

/// One request to one model.
fn ask_with(model: &str, instruction: &str, context: &str, key: &str) -> Result<Value, String> {
    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
    let agent = crate::addons::agent_with(std::time::Duration::from_secs(60), &url);
    let body = json!({
        "systemInstruction": {"parts": [{"text": RULES}]},
        "contents": [{"role": "user", "parts": [{"text": format!("{context}\nrequest: {instruction}")}]}],
        "generationConfig": {"temperature": 0.2, "responseMimeType": "application/json"}
    })
    .to_string();
    let resp = agent.post(&url).header("x-goog-api-key", key).header("content-type", "application/json").send(body.as_str()).map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    let mut answer = String::new();
    {
        use std::io::Read as _;
        resp.into_body().into_reader().take(4 << 20).read_to_string(&mut answer).map_err(|e| e.to_string())?;
    }
    if status != 200 {
        return Err(crate::semantic::said_in(&answer).unwrap_or_else(|| format!("HTTP {status}")));
    }
    let parsed: Value = serde_json::from_str(&answer).map_err(|e| format!("Gemini's answer did not read: {e}"))?;
    let text = parsed
        .get("candidates")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .and_then(|c| c.get("content"))
        .and_then(|c| c.get("parts"))
        .and_then(Value::as_array)
        .and_then(|p| p.first())
        .and_then(|p| p.get("text"))
        .and_then(Value::as_str)
        .ok_or("Gemini's answer had no text")?;
    serde_json::from_str(text).map_err(|e| format!("the plan did not read: {e}"))
}

/// One exchange for the chat bar: the sentence Atlas says back, and the ops it proposes (empty when there is nothing to do).
pub fn converse(instruction: &str, files: &[PathBuf], folder: &Path, key: &str) -> Result<(String, Vec<Value>), String> {
    let context = context_of(files, folder);
    let plan = ask(instruction, &context, key)?;
    let say = plan.get("say").and_then(Value::as_str).unwrap_or("").trim().to_string();
    let ops = plan.get("ops").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok((say, ops))
}

/// Runs a plan the chat bar showed and the person said yes to: the same confirmation the dialog gives, and the same undo entries.
pub fn confirm_ops(ops: Vec<Value>, files: Vec<PathBuf>, folder: PathBuf, window: &mut Window, cx: &mut App) {
    confirm(serde_json::json!({ "say": "", "ops": ops }), files, folder, window, cx);
}

/// The plan as lines for the person to read before anything happens.
fn plan_lines(ops: &[Value]) -> String {
    let mut out = String::new();
    for (i, op) in ops.iter().enumerate() {
        let kind = op.get("op").and_then(Value::as_str).unwrap_or("?");
        let path = op.get("path").and_then(Value::as_str).unwrap_or("?");
        let to = op.get("to").and_then(Value::as_str).unwrap_or("");
        let line = match kind {
            "rename" => format!("{}. {} → {}", i + 1, name_of(path), to),
            "move" => format!("{}. {} → {}", i + 1, name_of(path), to),
            "mkdir" => format!("{}. + {}", i + 1, path),
            "delete" => format!("{}. 🗑 {}", i + 1, name_of(path)),
            other => format!("{}. {} {}", i + 1, other, path),
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}

fn name_of(path: &str) -> String {
    Path::new(path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.to_string())
}

/// Shows the plan and runs it if the user says so. Nothing happens before that.
fn confirm(plan: Value, files: Vec<PathBuf>, folder: PathBuf, window: &mut Window, cx: &mut App) {
    use crate::prompt::{Button, Kind};
    let ops = plan.get("ops").and_then(Value::as_array).cloned().unwrap_or_default();
    let say = plan.get("say").and_then(Value::as_str).unwrap_or("").to_string();
    if ops.is_empty() {
        let said = if say.is_empty() { crate::t!("Yapılacak bir şey yok.").to_string() } else { say };
        crate::prompt::notice(crate::t!("Freezer"), said, window, cx);
        return;
    }
    let message = format!("{say}\n\n{}", plan_lines(&ops));
    let run = Button::new(crate::t!("Uygula"), Kind::Primary, move |_, _, _| match run_plan(&ops, &files, &folder) {
        // (the answer stays in the dialog, so the person reads what was done and closes it)
        Ok(done) => Err(done),
        Err(e) => Err(e),
    });
    crate::prompt::show(crate::t!("Plan"), Some(message), None, vec![run, Button::cancel()], window, cx);
}

/// Runs the plan: only what was picked, only inside the folder it was opened on, and every step on the undo stack.
fn run_plan(ops: &[Value], files: &[PathBuf], folder: &Path) -> Result<String, String> {
    let mut done: Vec<String> = Vec::new();
    for op in ops {
        let kind = op.get("op").and_then(Value::as_str).unwrap_or("").to_string();
        let path = PathBuf::from(op.get("path").and_then(Value::as_str).unwrap_or(""));
        let allowed = files.iter().any(|f| f == &path) || path.parent() == Some(folder);
        if !allowed {
            return Err(format!("{}: {}", crate::t!("plan bu dosyaya dokunamaz"), path.display()));
        }
        match kind.as_str() {
            "rename" => {
                let to = op.get("to").and_then(Value::as_str).unwrap_or("");
                if to.is_empty() || to.contains(['\\', '/']) {
                    return Err(format!("{}: {}", crate::t!("yeni ad geçersiz"), to));
                }
                let new = path.with_file_name(to);
                if new.exists() {
                    return Err(format!("{}: {}", crate::t!("bu ad zaten var"), new.display()));
                }
                std::fs::rename(&path, &new).map_err(|e| format!("{}: {e}", path.display()))?;
                crate::undo::push(UndoOp::Renamed { from: path.clone(), to: new.clone() });
                done.push(format!("{} → {}", name_of(&path.to_string_lossy()), to));
            }
            "move" => {
                let dir = PathBuf::from(op.get("to").and_then(Value::as_str).unwrap_or(""));
                // (a plan moves a file inside the folder it was opened on, never to somewhere else on the disk: a model that
                // answered "move the invoice to C:\Windows\System32" would otherwise be obeyed)
                if dir != folder && dir.parent() != Some(folder) {
                    return Err(format!("{}: {}", crate::t!("plan bu dosyaya dokunamaz"), dir.display()));
                }
                if !dir.is_dir() {
                    return Err(format!("{}: {}", crate::t!("böyle bir klasör yok"), dir.display()));
                }
                let target = dir.join(path.file_name().unwrap_or_default());
                rf_win::organize::move_no_replace(&path, &target).map_err(|e| format!("{}: {e}", path.display()))?;
                crate::undo::push(UndoOp::Transferred { kind: rf_win::fileops::Transfer::Move, pairs: vec![(path.clone(), target.clone())] });
                done.push(format!("{} → {}", name_of(&path.to_string_lossy()), dir.display()));
            }
            "mkdir" => {
                std::fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                crate::undo::push(UndoOp::Created { path: path.clone() });
                done.push(format!("+ {}", path.display()));
            }
            "delete" => {
                // (only to the Recycle Bin, and only on a drive that has one: the shell deletes for good where it has none)
                use rf_win::organize::Recycler as _;
                let tracker = std::sync::Arc::new(rf_win::fileops::Tracker::new(Box::new(|_, _, _| {}), std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))));
                let bin = rf_win::organize::ShellRecycler { tracker };
                if !bin.can_recycle(&path) || !bin.bin_takes(&path) {
                    return Err(format!("{}: {}", crate::t!("bu sürücünün geri dönüşüm kutusu yok"), path.display()));
                }
                let pairs = bin.recycle(std::slice::from_ref(&path)).map_err(|e| format!("{}: {e}", path.display()))?;
                if pairs.is_empty() {
                    return Err(format!("{}: {}", crate::t!("silinemedi"), path.display()));
                }
                crate::undo::push(UndoOp::Recycled { pairs });
                done.push(format!("🗑 {}", name_of(&path.to_string_lossy())));
            }
            other => return Err(format!("{}: {other}", crate::t!("bilinmeyen işlem"))),
        }
    }
    Ok(format!("{}\n{}", crate::t!("Yapıldı (Ctrl+Z geri alır):"), done.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rf-chat-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn op(kind: &str, path: &Path, to: &str) -> Value {
        serde_json::json!({ "op": kind, "path": path.to_string_lossy(), "to": to })
    }

    #[test]
    fn a_rename_inside_the_folder_runs() {
        let dir = temp_dir("rename");
        let file = dir.join("a.txt");
        std::fs::write(&file, b"x").unwrap();
        let done = run_plan(&[op("rename", &file, "b.txt")], &[file.clone()], &dir);
        assert!(done.is_ok(), "{done:?}");
        assert!(dir.join("b.txt").exists());
        assert!(!file.exists());
    }

    #[test]
    fn a_file_that_was_not_picked_is_left_alone() {
        let dir = temp_dir("picked");
        let picked = dir.join("a.txt");
        let other = dir.join("b.txt");
        std::fs::write(&picked, b"x").unwrap();
        std::fs::write(&other, b"y").unwrap();
        let outside = dir.parent().unwrap().join("elsewhere.txt");
        std::fs::write(&outside, b"z").unwrap();
        let done = run_plan(&[op("rename", &outside, "nope.txt")], &[picked], &dir);
        assert!(done.is_err());
        assert!(outside.exists());
    }

    #[test]
    fn a_move_out_of_the_folder_is_refused() {
        let dir = temp_dir("moveout");
        let file = dir.join("a.txt");
        std::fs::write(&file, b"x").unwrap();
        let elsewhere = std::env::temp_dir();
        let done = run_plan(&[op("move", &file, &elsewhere.to_string_lossy())], &[file.clone()], &dir);
        assert!(done.is_err(), "a move to {elsewhere:?} must be refused");
        assert!(file.exists());
    }

    #[test]
    fn a_move_into_a_folder_beside_it_runs() {
        let dir = temp_dir("movein");
        let file = dir.join("a.txt");
        let into = dir.join("done");
        std::fs::write(&file, b"x").unwrap();
        std::fs::create_dir_all(&into).unwrap();
        let done = run_plan(&[op("move", &file, &into.to_string_lossy())], &[file.clone()], &dir);
        assert!(done.is_ok(), "{done:?}");
        assert!(into.join("a.txt").exists());
    }

    #[test]
    fn a_rename_onto_a_name_that_is_there_is_refused() {
        let dir = temp_dir("taken");
        let file = dir.join("a.txt");
        std::fs::write(&file, b"x").unwrap();
        std::fs::write(dir.join("b.txt"), b"y").unwrap();
        let done = run_plan(&[op("rename", &file, "b.txt")], &[file.clone()], &dir);
        assert!(done.is_err());
        assert!(file.exists());
    }
}
