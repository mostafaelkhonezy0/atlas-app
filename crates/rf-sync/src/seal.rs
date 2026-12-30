//! The seal: a file's bytes before they leave the device.
//!
//! XChaCha20-Poly1305 with a key made from the folder key, and a nonce made from the file's opaque id and the version it is being
//! written as. Both sides derive the same nonce without a counter to keep, and a version is written once, so a nonce is never used
//! twice. What the server holds is one blob per file: no name, no type, no size it could trust, and nothing it can open.

use anyhow::{Result, anyhow};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use sha2::{Digest, Sha256};

use crate::ids::{FolderKey, OpaqueId};

/// A key that only seals: kept apart from the id key so one cannot be learned from the other.
fn seal_key(folder: &FolderKey) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"freezer-seal-v1");
    h.update(folder.secret());
    h.finalize().into()
}

/// The nonce for one (file, version): 24 bytes, the same on every device that holds the key.
fn nonce(id: &OpaqueId, version: u64) -> [u8; 24] {
    let mut h = Sha256::new();
    h.update(b"freezer-nonce-v1");
    h.update(id.as_str().as_bytes());
    h.update(version.to_le_bytes());
    let digest = h.finalize();
    let mut out = [0u8; 24];
    out.copy_from_slice(&digest[..24]);
    out
}

/// Seals a file's bytes for one version. The id travels as associated data, so a blob cannot be moved to another file's name.
pub fn seal(folder: &FolderKey, id: &OpaqueId, version: u64, plain: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new(Key::from_slice(&seal_key(folder)));
    let nonce = nonce(id, version);
    cipher
        .encrypt(XNonce::from_slice(&nonce), Payload { msg: plain, aad: id.as_str().as_bytes() })
        .map_err(|_| anyhow!("the file could not be sealed"))
}

/// Opens a blob the server returned.
pub fn open(folder: &FolderKey, id: &OpaqueId, version: u64, sealed: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new(Key::from_slice(&seal_key(folder)));
    let nonce = nonce(id, version);
    cipher
        .decrypt(XNonce::from_slice(&nonce), Payload { msg: sealed, aad: id.as_str().as_bytes() })
        .map_err(|_| anyhow!("the file could not be opened with this folder key"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> FolderKey {
        FolderKey::from_bytes([3u8; 32])
    }

    #[test]
    fn what_goes_up_comes_back_whole() {
        let id = OpaqueId::from_str("aa");
        let sealed = seal(&key(), &id, 1, b"holiday photo").unwrap();
        assert_ne!(sealed, b"holiday photo");
        assert_eq!(open(&key(), &id, 1, &sealed).unwrap(), b"holiday photo");
    }

    #[test]
    fn another_key_cannot_open_it() {
        let id = OpaqueId::from_str("aa");
        let sealed = seal(&key(), &id, 1, b"secret").unwrap();
        assert!(open(&FolderKey::from_bytes([4u8; 32]), &id, 1, &sealed).is_err());
    }

    #[test]
    fn a_blob_cannot_be_moved_to_another_file() {
        let sealed = seal(&key(), &OpaqueId::from_str("aa"), 1, b"secret").unwrap();
        assert!(open(&key(), &OpaqueId::from_str("bb"), 1, &sealed).is_err());
    }

    #[test]
    fn a_tampered_blob_is_refused() {
        let id = OpaqueId::from_str("aa");
        let mut sealed = seal(&key(), &id, 1, b"secret").unwrap();
        let last = sealed.len() - 1;
        sealed[last] ^= 1;
        assert!(open(&key(), &id, 1, &sealed).is_err());
    }
}
