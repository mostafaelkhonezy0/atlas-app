//! The transport: the only place that talks to a server.
//!
//! It deals in opaque ids and sealed bytes and knows nothing about names, paths or what a file is. The Cloudflare side (a Worker in
//! front of a Durable Object per folder, on the free plan, with no R2) implements it over HTTPS; [`Memory`] is the same thing in a
//! map, so the engine and its tests run without a network and the same code path serves both.

use std::collections::BTreeMap;

use anyhow::Result;

use crate::ids::OpaqueId;
use crate::index::Index;

/// What a server has to be able to do for a shared folder. Blocking, so a caller on a thread of its own is enough on both platforms.
pub trait Transport {
    /// The folder's list: ids, versions, sizes and times, and nothing about the files.
    fn index(&self, folder: &OpaqueId) -> Result<Index>;
    /// The sealed bytes of one file at one version.
    fn get(&self, folder: &OpaqueId, id: &OpaqueId) -> Result<Vec<u8>>;
    /// Put sealed bytes up as the next version, with the file's sealed path, and answer with the entry the server now holds.
    fn put(&self, folder: &OpaqueId, id: &OpaqueId, sealed: &[u8], sealed_path: &str, device: &str, now: i64) -> Result<crate::index::Entry>;
    /// Remove one file.
    fn delete(&self, folder: &OpaqueId, id: &OpaqueId) -> Result<()>;
}

/// The transport the tests and a dry run use: the server's part kept in a map.
#[derive(Default)]
pub struct Memory {
    folders: std::sync::Mutex<BTreeMap<String, BTreeMap<String, Held>>>,
}

/// One file as the memory server holds it: what the index says and the blob itself.
#[derive(Clone, Default)]
struct Held {
    version: u64,
    sealed: Vec<u8>,
    written: i64,
    device: String,
    path: String,
}

impl Transport for Memory {
    fn index(&self, folder: &OpaqueId) -> Result<Index> {
        let all = self.folders.lock().unwrap_or_else(|p| p.into_inner());
        let mut index = Index::default();
        if let Some(files) = all.get(folder.as_str()) {
            for (id, f) in files {
                index.insert(crate::index::Entry {
                    id: OpaqueId::from_str(id),
                    version: f.version,
                    size: f.sealed.len() as u64,
                    written: f.written,
                    device: f.device.clone(),
                    path: f.path.clone(),
                });
            }
        }
        Ok(index)
    }

    fn get(&self, folder: &OpaqueId, id: &OpaqueId) -> Result<Vec<u8>> {
        let all = self.folders.lock().unwrap_or_else(|p| p.into_inner());
        all.get(folder.as_str())
            .and_then(|f| f.get(id.as_str()))
            .map(|f| f.sealed.clone())
            .ok_or_else(|| anyhow::anyhow!("no such file"))
    }

    fn put(&self, folder: &OpaqueId, id: &OpaqueId, sealed: &[u8], sealed_path: &str, device: &str, now: i64) -> Result<crate::index::Entry> {
        let mut all = self.folders.lock().unwrap_or_else(|p| p.into_inner());
        let files = all.entry(folder.as_str().to_string()).or_default();
        let version = files.get(id.as_str()).map(|f| f.version + 1).unwrap_or(1);
        files.insert(
            id.as_str().to_string(),
            Held { version, sealed: sealed.to_vec(), written: now, device: device.to_string(), path: sealed_path.to_string() },
        );
        Ok(crate::index::Entry {
            id: id.clone(),
            version,
            size: sealed.len() as u64,
            written: now,
            device: device.to_string(),
            path: sealed_path.to_string(),
        })
    }

    fn delete(&self, folder: &OpaqueId, id: &OpaqueId) -> Result<()> {
        let mut all = self.folders.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(files) = all.get_mut(folder.as_str()) {
            files.remove(id.as_str());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_put_is_a_new_version_each_time() {
        let t = Memory::default();
        let (folder, id) = (OpaqueId::from_str("f"), OpaqueId::from_str("i"));
        assert_eq!(t.put(&folder, &id, b"one", "aa", "me", 1).unwrap().version, 1);
        assert_eq!(t.put(&folder, &id, b"two", "aa", "me", 2).unwrap().version, 2);
        assert_eq!(t.index(&folder).unwrap().entries.len(), 1);
        assert_eq!(t.get(&folder, &id).unwrap(), b"two");
        t.delete(&folder, &id).unwrap();
        assert!(t.index(&folder).unwrap().entries.is_empty());
    }
}
