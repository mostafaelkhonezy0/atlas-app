//! The Cloudflare side of the transport: the same four calls, over HTTPS.
//!
//! The client is a trait of its own so this crate needs no HTTP stack of its own: the app hands it whatever it already uses, and the
//! tests hand it a map. Every call carries only opaque ids and sealed bytes, so this layer never sees a name or a readable byte.

use anyhow::{Result, anyhow};
use serde::Deserialize;

use crate::ids::OpaqueId;
use crate::index::{Entry, Index};
use crate::transport::Transport;

/// The smallest HTTP a sync needs: one call, one answer.
pub trait Http {
    fn get(&self, url: &str) -> Result<Vec<u8>>;
    fn put(&self, url: &str, body: &[u8], headers: &[(&str, &str)]) -> Result<Vec<u8>>;
    fn delete(&self, url: &str) -> Result<()>;
}

/// A folder on Cloudflare, reached through [`Http`].
pub struct Cloudflare<'a> {
    pub base: String,
    pub http: &'a dyn Http,
}

impl<'a> Cloudflare<'a> {
    fn url(&self, folder: &OpaqueId, rest: &str) -> String {
        format!("{}/f/{}/{}", self.base.trim_end_matches('/'), folder, rest)
    }
}

#[derive(Deserialize)]
struct Answer {
    id: String,
    version: u64,
    size: u64,
    written: i64,
    device: String,
    #[serde(default)]
    path: String,
}

impl<'a> Transport for Cloudflare<'a> {
    fn index(&self, folder: &OpaqueId) -> Result<Index> {
        let body = self.http.get(&self.url(folder, "index"))?;
        serde_json::from_slice(&body).map_err(|e| anyhow!("the folder's list did not read: {e}"))
    }

    fn get(&self, folder: &OpaqueId, id: &OpaqueId) -> Result<Vec<u8>> {
        self.http.get(&self.url(folder, &format!("blob/{id}")))
    }

    fn put(&self, folder: &OpaqueId, id: &OpaqueId, sealed: &[u8], sealed_path: &str, device: &str, now: i64) -> Result<Entry> {
        let written = now.to_string();
        let body = self.http.put(
            &self.url(folder, &format!("blob/{id}")),
            sealed,
            &[("x-device", device), ("x-written", &written), ("x-path", sealed_path), ("content-type", "application/octet-stream")],
        )?;
        let a: Answer = serde_json::from_slice(&body).map_err(|e| anyhow!("the answer did not read: {e}"))?;
        Ok(Entry { id: OpaqueId::from_str(&a.id), version: a.version, size: a.size, written: a.written, device: a.device, path: a.path })
    }

    fn delete(&self, folder: &OpaqueId, id: &OpaqueId) -> Result<()> {
        self.http.delete(&self.url(folder, &format!("blob/{id}")))
    }
}
