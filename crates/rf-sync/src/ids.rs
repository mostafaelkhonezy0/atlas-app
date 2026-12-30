//! Names that stay on the device.
//!
//! A path inside the shared folder never leaves it as words: the id the server sees is `SHA-256(key, normalised path)` cut to 32 hex
//! characters, with the key derived from the folder key and the folder's own id. Two devices with the same folder key compute the
//! same id for the same path, which is all the server needs to keep them together, and nothing else.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The folder's secret: 32 bytes, made once on the device that shares the folder and carried to the others by hand.
#[derive(Clone, PartialEq, Eq)]
pub struct FolderKey([u8; 32]);

impl FolderKey {
    pub fn from_bytes(bytes: [u8; 32]) -> FolderKey {
        FolderKey(bytes)
    }

    /// The share code a person carries: 64 hex characters, grouped for reading aloud.
    pub fn share_code(&self) -> String {
        let hex: String = self.0.iter().map(|b| format!("{b:02x}")).collect();
        hex.as_bytes()
            .chunks(8)
            .map(|c| std::str::from_utf8(c).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("-")
    }

    /// Reads a share code back, with or without the groups' dashes.
    pub fn from_share_code(code: &str) -> Option<FolderKey> {
        let hex: String = code.chars().filter(|c| c.is_ascii_hexdigit()).collect();
        if hex.len() != 64 {
            return None;
        }
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
        }
        Some(FolderKey(out))
    }

    /// The bytes, for the layer that seals a file's content with them.
    pub(crate) fn secret(&self) -> [u8; 32] {
        self.0
    }

    /// The key the server sees nothing about: it only ever sees the ids this makes.
    fn subkey(&self, purpose: &[u8]) -> [u8; 32] {
        let mut h = Sha256::new();
        h.update(b"freezer-share-v1");
        h.update(purpose);
        h.update(self.0);
        h.finalize().into()
    }

    /// The id of a path: the same on every device that holds this key, and meaningless to the server.
    pub fn id_of(&self, path: &str) -> OpaqueId {
        let key = self.subkey(b"id");
        let mut h = Sha256::new();
        h.update(key);
        h.update(normalise(path).as_bytes());
        let digest = h.finalize();
        OpaqueId(hex32(&digest[..16]))
    }

    /// The folder's own id, which names the room on the server.
    pub fn folder_id(&self) -> OpaqueId {
        let digest = self.subkey(b"folder");
        OpaqueId(hex32(&digest[..16]))
    }
}

impl std::fmt::Debug for FolderKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // a key never reaches a log
        f.write_str("FolderKey(…)")
    }
}

/// A name the server sees: 32 hex characters, and nothing about the file it stands for.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct OpaqueId(String);

impl OpaqueId {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// An id read back from the server or from a test: kept as it is, because the server only ever answers with ids it was given.
    pub fn from_str(id: &str) -> OpaqueId {
        OpaqueId(id.to_string())
    }
}

impl std::fmt::Display for OpaqueId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn hex32(bytes: &[u8]) -> String {
    hex(bytes)
}

/// Bytes as lowercase hex: how a sealed path travels in the folder's list, where the server keeps it as text it cannot read.
pub fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Reads hex back; `None` when a character is not hex or the digits do not make whole bytes.
pub fn unhex(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u8> = text
        .trim()
        .bytes()
        .map(|c| (c as char).to_digit(16).map(|d| d as u8))
        .collect::<Option<Vec<u8>>>()?;
    if digits.len() % 2 != 0 {
        return None;
    }
    Some(digits.chunks(2).map(|p| p[0] << 4 | p[1]).collect())
}

/// A path as both sides must spell it: forward slashes, no leading or trailing one, and the case kept (Windows keeps case for
/// display, and two files that differ only in case are two files there too).
pub fn normalise(path: &str) -> String {
    path.replace('\\', "/").trim_matches('/').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> FolderKey {
        FolderKey::from_bytes([7u8; 32])
    }

    #[test]
    fn the_same_path_gives_the_same_id_on_every_device() {
        let a = key().id_of("Photos/2026/holiday.jpg");
        let b = key().id_of("Photos\\2026\\holiday.jpg");
        assert_eq!(a, b);
        assert_eq!(a.as_str().len(), 32);
    }

    #[test]
    fn a_different_key_gives_a_different_id() {
        let other = FolderKey::from_bytes([8u8; 32]);
        assert_ne!(key().id_of("a.txt"), other.id_of("a.txt"));
    }

    #[test]
    fn the_id_says_nothing_about_the_name() {
        let id = key().id_of("secret salary.xlsx");
        assert!(!id.as_str().contains("secret"));
        assert!(id.as_str().chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn a_share_code_survives_the_round_trip() {
        let code = key().share_code();
        assert_eq!(FolderKey::from_share_code(&code), Some(key()));
        assert_eq!(FolderKey::from_share_code("nope"), None);
    }
}
