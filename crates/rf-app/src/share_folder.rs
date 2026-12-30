//! The shared folder in the program: the two things `rf-sync` needs from the app, and the run that joins them.
//!
//! The engine in `rf-sync` holds no path and no network: it is handed a [`Files`] over the chosen folder and a [`Transport`] over the
//! server. Both live here, because both are the app's business: the folder is the person's own path, and the network is the one
//! `ureq` the program already ships for its add-ons and its update check. Nothing in this file is Windows-only or Linux-only.

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use rf_sync::cloudflare::{Cloudflare, Http};
use rf_sync::engine;
use rf_sync::ids::{FolderKey, OpaqueId};
use rf_sync::plan::Plan;
use rf_sync::tree::{self, Found};
use rf_sync::transport::Transport;

use crate::settings::Settings;

/// The address the shared folder talks to when the person has not named one.
pub const DEFAULT_SERVER: &str = "https://freezer-share.workers.dev";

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

    fn write(&self, id: &OpaqueId, bytes: &[u8]) -> Result<()> {
        let path = self.at(id).ok_or_else(|| anyhow!("no such file in the shared folder"))?;
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        Ok(std::fs::write(path, bytes)?)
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
    let remote = transport.index(&folder_id)?;
    let agreed: std::collections::BTreeMap<OpaqueId, u64> = std::collections::BTreeMap::new();
    let locals = tree::locals(&key, &folder.files, &agreed);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let device = crate::installer::version();
    let plan = Plan::make(&locals, &remote, now, &device);
    engine::run(&plan, &key, &folder_id, &folder, &transport, &device, now)
}

/// Makes a key for a folder that is being shared for the first time, and answers its share code.
pub fn new_share_code() -> Result<String> {
    // the key comes from the system's own randomness (the same source the TLS stack draws on), so two folders never share one
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| anyhow!("no randomness on this system: {e}"))?;
    Ok(FolderKey::from_bytes(bytes).share_code())
}
