//! The shared folder in the program: the two things `rf-sync` needs from the app, and the run that joins them.
//!
//! The engine in `rf-sync` holds no path and no network: it is handed a [`Files`] over the chosen folder and a [`Transport`] over the
//! server. Both live here, because both are the app's business: the folder is the person's own path, and the network is the one
//! `ureq` the program already ships for its add-ons and its update check. Nothing in this file is Windows-only or Linux-only.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use rf_sync::cloudflare::{Cloudflare, Http};
use rf_sync::engine;
use rf_sync::ids::{FolderKey, OpaqueId};
use rf_sync::index::Agreed;
use rf_sync::plan::Plan;
use rf_sync::tree::{self, Found};
use rf_sync::transport::Transport;

use crate::settings::Settings;

/// The address the shared folder talks to when the person has not named one.
pub const DEFAULT_SERVER: &str = "https://freezer-share.elkhonizy6.workers.dev";

/// The folder as `rf-sync` sees it: a path per opaque id, and the bytes there.
pub struct Folder {
    root: PathBuf,
    files: Vec<Found>,
    key: FolderKey,
}

impl Folder {
    pub fn open(root: impl Into<PathBuf>, key: FolderKey) -> Result<Folder> {
        let root = root.into();
        if !root.is_dir() {
            return Err(anyhow!("the shared folder is not there"));
        }
        let files = tree::list(&root)?;
        Ok(Folder { root, files, key })
    }

    fn at(&self, id: &OpaqueId) -> Option<PathBuf> {
        tree::path_of(&self.files, &self.key, id).map(|rel| self.root.join(rel))
    }
}

impl rf_sync::engine::Files for Folder {
    fn path_of(&self, id: &OpaqueId) -> Option<PathBuf> {
        self.at(id)
    }

    fn read(&self, id: &OpaqueId) -> Result<Vec<u8>> {
        let path = self.at(id).ok_or_else(|| anyhow!("no such file in the shared folder"))?;
        Ok(std::fs::read(path)?)
    }

    fn rel_of(&self, id: &OpaqueId) -> Option<String> {
        tree::path_of(&self.files, &self.key, id).map(|p| p.to_string_lossy().replace('\\', "/"))
    }

    fn write_at(&self, rel: &str, bytes: &[u8]) -> Result<()> {
        // (the path comes from another device: it is sealed, so only a device with the key could have made it, but a path is still
        // checked before it is followed - nothing outside the shared folder is ever written)
        let path = inside(rel).ok_or_else(|| anyhow!("the path another device sent was not usable"))?;
        let full = self.root.join(path);
        if let Some(parent) = full.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        Ok(std::fs::write(full, bytes)?)
    }

    fn remove(&self, id: &OpaqueId) -> Result<()> {
        if let Some(path) = self.at(id) {
            let _ = std::fs::remove_file(path);
        }
        Ok(())
    }

    fn written(&self, id: &OpaqueId) -> Option<i64> {
        self.at(id).and_then(|p| std::fs::metadata(p).ok()).and_then(|m| {
            m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64)
        })
    }
}

/// A path inside the folder, from the slash-separated spelling the ids are made from. `None` for anything that would leave the
/// folder or is not a plain name: a device with the key is trusted, but a bug is not worth a write outside the folder.
fn inside(rel: &str) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for part in rel.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains(':') || part.contains('\\') {
            return None;
        }
        out.push(part);
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

/// Where the program keeps what a share needs between runs: the folder's agreement with the server, and this device's own name.
fn state_dir() -> PathBuf {
    match std::env::var_os("RUSTYFILES_CONFIG_DIR").map(PathBuf::from).or_else(rf_win::portable::data_dir) {
        Some(cfg) => cfg.join("sync"),
        None => std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("atlas").join("sync"),
    }
}

/// The versions this device last agreed on with the server, by file id: without it every run would send every file again, and a
/// deletion here could not be told from a file that is new there.
fn load_agreement(folder_id: &OpaqueId) -> BTreeMap<OpaqueId, Agreed> {
    let path = state_dir().join(format!("{}.json", folder_id.as_str()));
    let Ok(bytes) = std::fs::read(path) else { return BTreeMap::new() };
    let Ok(map) = serde_json::from_slice::<BTreeMap<String, Agreed>>(&bytes) else { return BTreeMap::new() };
    map.into_iter().map(|(id, agreed)| (OpaqueId::from_str(&id), agreed)).collect()
}

fn save_agreement(folder_id: &OpaqueId, agreed: &BTreeMap<OpaqueId, Agreed>) {
    let dir = state_dir();
    let _ = std::fs::create_dir_all(&dir);
    let map: BTreeMap<&str, Agreed> = agreed.iter().map(|(id, a)| (id.as_str(), *a)).collect();
    if let Ok(json) = serde_json::to_vec(&map) {
        let _ = std::fs::write(dir.join(format!("{}.json", folder_id.as_str())), json);
    }
}

/// This device's own name, made once: it is how a device recognises the versions it wrote itself, and what another machine on
/// the network sees when it looks for a device to pair with.
pub(crate) fn device_id() -> String {
    let path = state_dir().join("device");
    if let Ok(text) = std::fs::read_to_string(&path) {
        let name = text.trim().to_string();
        if !name.is_empty() {
            return name;
        }
    }
    let mut bytes = [0u8; 8];
    let made = match getrandom::fill(&mut bytes) {
        Ok(()) => bytes.iter().map(|b| format!("{b:02x}")).collect::<String>(),
        Err(_) => "device".to_string(),
    };
    let _ = std::fs::create_dir_all(state_dir());
    let _ = std::fs::write(&path, &made);
    made
}

/// The network, through the one `ureq` the program ships.
pub struct Net {
    agent: ureq::Agent,
}

impl Net {
    pub fn new() -> Net {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(30)))
            .http_status_as_error(false)
            .build()
            .into();
        Net { agent }
    }

    fn ua() -> String {
        format!("freezer/{}", crate::installer::version())
    }
}

impl Http for Net {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let mut resp = self.agent.get(url).header("User-Agent", Self::ua()).call().map_err(|e| anyhow!("{e}"))?;
        if resp.status().as_u16() != 200 {
            return Err(anyhow!("the server answered {}", resp.status().as_u16()));
        }
        Ok(resp.body_mut().read_to_vec().map_err(|e| anyhow!("{e}"))?)
    }

    fn put(&self, url: &str, body: &[u8], headers: &[(&str, &str)]) -> Result<Vec<u8>> {
        let mut req = self.agent.put(url).header("User-Agent", Self::ua());
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let mut resp = req.send(body).map_err(|e| anyhow!("{e}"))?;
        if resp.status().as_u16() != 200 {
            return Err(anyhow!("the server answered {}", resp.status().as_u16()));
        }
        Ok(resp.body_mut().read_to_vec().map_err(|e| anyhow!("{e}"))?)
    }

    fn delete(&self, url: &str) -> Result<()> {
        let resp = self.agent.delete(url).header("User-Agent", Self::ua()).call().map_err(|e| anyhow!("{e}"))?;
        if resp.status().as_u16() >= 300 {
            return Err(anyhow!("the server answered {}", resp.status().as_u16()));
        }
        Ok(())
    }
}


/// The path the folder's own look lives under on the server: the same reserved name the phone reads.
const LOOK_PATH: &str = ".freezer-appearance";

/// The look this machine gave the shared folder in "Customise folder" (the context menu's colour and picture), as the three the
/// design file composes with: the colour's place in its table, the picture's place, and the palette's deep shade the picture takes.
/// A folder that was never given one publishes nothing, and the phone keeps the design's plain folder.
fn look_record(settings: &Settings, root: &Path) -> Option<Vec<u8>> {
    let (_, colour, pic) = settings.folder_looks.iter().find(|(p, _, _)| p == root)?;
    let base = rf_ui::folder_look::PALETTES.iter().position(|p| p.key == colour.as_str())?;
    let glyph = rf_ui::folder_look::PICTURES.iter().position(|p| p.key == pic.as_str())?;
    let accent = rf_ui::folder_look::palette(colour).deep;
    serde_json::to_vec(&serde_json::json!({ "base": base, "glyph": glyph, "accent": accent })).ok()
}

/// Puts the folder's look up when what the folder holds is not it: the colour and the picture chosen here, for the phone to draw.
fn publish_look(key: &FolderKey, folder_id: &OpaqueId, transport: &Cloudflare, device: &str, settings: &Settings, root: &Path, remote: &rf_sync::index::Index, now: i64) {
    let Some(record) = look_record(settings, root) else { return };
    let id = key.id_of(LOOK_PATH);
    let held = remote.get(&id);
    if let Some(entry) = held
        && let Ok(sealed) = transport.get(folder_id, &id)
        && rf_sync::seal::open(key, &id, entry.version, &sealed).map(|plain| plain == record).unwrap_or(false)
    {
        return;
    }
    let version = held.map(|e| e.version + 1).unwrap_or(1);
    let Ok(sealed) = rf_sync::seal::seal(key, &id, version, &record) else { return };
    let Ok(sealed_path) = rf_sync::seal::seal_path(key, &id, LOOK_PATH) else { return };
    let _ = transport.put(folder_id, &id, &sealed, &rf_sync::ids::hex(&sealed_path), device, now);
}

/// One run of the shared folder, from the settings as they are: reads the folder, asks the server what it holds, works out the plan
/// and runs it. Blocking: the caller puts it on a thread of its own so the window never waits.
pub fn sync_now(settings: &Settings) -> Result<rf_sync::Outcome> {
    let key = FolderKey::from_share_code(&settings.share_code).ok_or_else(|| anyhow!("no share code yet"))?;
    let root = Path::new(&settings.share_root);
    let folder = Folder::open(root, key.clone())?;
    let net = Net::new();
    let server = if settings.share_server.trim().is_empty() { DEFAULT_SERVER.to_string() } else { settings.share_server.clone() };
    let transport = Cloudflare { base: server, http: &net };
    let folder_id = key.folder_id();
    let agreed = load_agreement(&folder_id);
    let remote = transport.index(&folder_id)?;
    let locals = tree::locals(root, &key, &folder.files, &agreed);
    // (what this device had at the last agreement and no longer has: its own deletions, which the server follows)
    let gone: BTreeMap<OpaqueId, Agreed> =
        agreed.iter().filter(|(id, _)| !locals.contains_key(*id)).map(|(id, a)| (id.clone(), *a)).collect();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let device = device_id();
    let plan = Plan::make(&locals, &remote, &gone, now, &device);
    let out = engine::run(&plan, &key, &folder_id, &folder, &transport, &device, now)?;
    // the folder's own colour and picture, so the same folder draws the same way on the phone
    publish_look(&key, &folder_id, &transport, &device, settings, root, &remote, now);
    // what both sides agree on now: every file this device has, at the version the server holds after the run
    if let Ok(remote) = transport.index(&folder_id) {
        let mut now_agreed = BTreeMap::new();
        if let Ok(files) = tree::list(root) {
            for f in &files {
                let id = f.id(&key);
                if let Some(entry) = remote.get(&id) {
                    let hash = tree::hash_for(root, f, agreed.get(&id).copied());
                    now_agreed.insert(id, Agreed { version: entry.version, size: f.size, written: f.written, hash });
                }
            }
        }
        save_agreement(&folder_id, &now_agreed);
    }
    Ok(out)
}

/// One machine the folder has seen, as the server's own index tells it: how many files it last wrote there, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceRow {
    pub id: String,
    /// This machine, so the page can say which row is the one in front of the person.
    pub mine: bool,
    pub files: usize,
    /// The last moment this machine wrote a file, in milliseconds since the epoch.
    pub last_written: i64,
}

/// The machines that have written to this folder: the index groups every file by the device that put it there. A read of the server
/// only; it changes nothing.
pub fn devices(settings: &Settings) -> Result<Vec<DeviceRow>> {
    let key = FolderKey::from_share_code(&settings.share_code).ok_or_else(|| anyhow!("no share code yet"))?;
    let net = Net::new();
    let server = if settings.share_server.trim().is_empty() { DEFAULT_SERVER.to_string() } else { settings.share_server.clone() };
    let transport = Cloudflare { base: server, http: &net };
    let index = transport.index(&key.folder_id())?;
    let mine = device_id();
    let mut rows: BTreeMap<String, DeviceRow> = BTreeMap::new();
    for entry in &index.entries {
        let row = rows.entry(entry.device.clone()).or_insert_with(|| DeviceRow {
            id: entry.device.clone(),
            mine: entry.device == mine,
            files: 0,
            last_written: 0,
        });
        row.files += 1;
        row.last_written = row.last_written.max(entry.written);
    }
    let mut out: Vec<DeviceRow> = rows.into_values().collect();
    out.sort_by(|a, b| b.last_written.cmp(&a.last_written));
    Ok(out)
}

/// Copies files and folders into the shared folder - the right-click row "copy to the shared folder". A plain copy: the sync run
/// picks up whatever stands in the folder, so nothing else is needed. Answers how many items it copied.
pub fn copy_into_share(settings: &Settings, paths: &[PathBuf]) -> Result<usize> {
    let root = settings.share_root.trim();
    if root.is_empty() {
        return Err(anyhow!("no shared folder yet"));
    }
    let root = Path::new(root);
    let mut done = 0;
    for src in paths {
        let Some(name) = src.file_name() else { continue };
        let dest = root.join(name);
        // (a file already in the folder is not copied onto itself)
        if dest == *src {
            continue;
        }
        if src.is_dir() {
            copy_tree(src, &dest)?;
        } else {
            std::fs::copy(src, &dest)?;
        }
        done += 1;
    }
    Ok(done)
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Makes a key for a folder that is being shared for the first time, and answers its share code.
pub fn new_share_code() -> Result<String> {
    // the key comes from the system's own randomness (the same source the TLS stack draws on), so two folders never share one
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| anyhow!("no randomness on this system: {e}"))?;
    Ok(FolderKey::from_bytes(bytes).share_code())
}
