//! The index: what the server holds for a folder, as each device sees it.
//!
//! One entry per file: its opaque id, the version the server has, its size, and the moment it was last written. Nothing else travels:
//! the path stays on the device and is recovered from the id, and the content is sealed before it leaves.

use serde::{Deserialize, Serialize};

use crate::ids::OpaqueId;

/// One file, as the server knows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// The opaque id of the file's path.
    pub id: OpaqueId,
    /// The version the server holds: a number that only goes up, so a device can say which copy is newer.
    pub version: u64,
    /// How many bytes the sealed blob takes.
    pub size: u64,
    /// When that version was written, in milliseconds since the epoch.
    pub written: i64,
    /// The device that wrote it, so a device recognises its own writes and does not send them back.
    pub device: String,
}

/// A folder's whole list, as one read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Index {
    pub entries: Vec<Entry>,
}

impl Index {
    pub fn get(&self, id: &OpaqueId) -> Option<&Entry> {
        self.entries.iter().find(|e| &e.id == id)
    }

    pub fn insert(&mut self, entry: Entry) {
        match self.entries.iter_mut().find(|e| e.id == entry.id) {
            Some(slot) => *slot = entry,
            None => self.entries.push(entry),
        }
    }

    pub fn remove(&mut self, id: &OpaqueId) -> Option<Entry> {
        let at = self.entries.iter().position(|e| &e.id == id)?;
        Some(self.entries.remove(at))
    }
}

/// What a device holds locally: the same shape, with the version it last saw from the server.
#[derive(Clone, Debug, PartialEq)]
pub struct Local {
    pub id: OpaqueId,
    /// The size on disk, used to skip a file whose bytes did not change.
    pub size: u64,
    /// When the file was last written on this device, in milliseconds since the epoch.
    pub written: i64,
    /// The server version this device last agreed on, if any.
    pub synced: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, version: u64) -> Entry {
        Entry { id: OpaqueId::from_str(id), version, size: 10, written: 0, device: "a".into() }
    }

    #[test]
    fn an_entry_is_replaced_not_duplicated() {
        let mut index = Index::default();
        index.insert(entry("aa", 1));
        index.insert(entry("aa", 2));
        assert_eq!(index.entries.len(), 1);
        assert_eq!(index.get(&OpaqueId::from_str("aa")).map(|e| e.version), Some(2));
    }

    #[test]
    fn a_removed_entry_is_gone() {
        let mut index = Index::default();
        index.insert(entry("aa", 1));
        assert!(index.remove(&OpaqueId::from_str("aa")).is_some());
        assert!(index.entries.is_empty());
    }
}
