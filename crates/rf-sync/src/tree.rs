//! The folder on disk, listed the same way on Windows and on Linux.
//!
//! Nothing here calls a platform API: a folder is walked with `std::fs`, a path is turned into the slash-separated spelling the ids
//! are made from, and a file's change is its size and the moment it was last written. The two systems differ in where the folder is
//! and in what a name may contain, and neither of those reaches this code: the app hands it a root and it answers with paths
//! relative to that root.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use anyhow::Result;

use crate::ids::{FolderKey, OpaqueId, normalise};
use crate::index::{Agreed, Local};

/// One file found in the folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// The path inside the folder, with forward slashes, as both systems spell it for the ids.
    pub path: String,
    pub size: u64,
    pub written: i64,
}

impl Found {
    pub fn id(&self, key: &FolderKey) -> OpaqueId {
        key.id_of(&self.path)
    }
}

/// Walks `root` and answers every file in it, skipping the folders a share never carries (a version-control folder, the recycle
/// bin's leftovers, and the app's own temporary files).
pub fn list(root: &Path) -> Result<Vec<Found>> {
    let mut out = Vec::new();
    walk(root, root, &mut out)?;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<Found>) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Ok(()) };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if skip(&name) {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            walk(root, &path, out)?;
        } else if meta.is_file() {
            let Some(rel) = path.strip_prefix(root).ok().map(|p| normalise(&p.to_string_lossy())) else { continue };
            if rel.is_empty() {
                continue;
            }
            out.push(Found { path: rel, size: meta.len(), written: written_ms(&meta) });
        }
    }
    Ok(())
}

/// What a share leaves out: the folders that hold a program's own bookkeeping, and the files a half-written copy leaves behind.
fn skip(name: &str) -> bool {
    matches!(name, ".git" | ".svn" | ".hg" | "$RECYCLE.BIN" | "System Volume Information" | "node_modules")
        || name.ends_with(".tmp")
        || name.ends_with(".part")
        || name.starts_with("~$")
        || name == ".DS_Store"
}

fn written_ms(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The folder as the plan wants it: one [`Local`] per file, keyed by its opaque id, with the server version this device last agreed
/// on taken from `agreed` (the ids it saw at the last successful run).
pub fn locals(root: &Path, key: &FolderKey, files: &[Found], agreed: &BTreeMap<OpaqueId, Agreed>) -> BTreeMap<OpaqueId, Local> {
    let mut out = BTreeMap::new();
    for f in files {
        let id = f.id(key);
        let synced = agreed.get(&id).copied();
        let hash = hash_for(root, f, synced);
        out.insert(id.clone(), Local { id: id.clone(), size: f.size, written: f.written, hash, synced });
    }
    out
}

/// A file's content as one number. Two writes of the same length inside one timestamp tick leave a size and a date that read as
/// nothing happened, so a file whose date is fresh is read and fingerprinted instead of being trusted.
pub fn fingerprint(bytes: &[u8]) -> u64 {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    u64::from_be_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]])
}

/// How recent a write has to be for its date to be doubted: a save and the sync that follows it are seconds apart, and a file
/// written minutes ago has a date that a second write would have moved.
const AMBIGUOUS_MS: i64 = 10 * 60 * 1000;
/// Above this, a file is not read on a guess: the size and the date stand (a video does not change under the same length).
const FINGERPRINT_LIMIT: u64 = 32 * 1024 * 1024;

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The fingerprint to keep for a file: read now when its date is fresh (or when the agreement has none yet and the size and date
/// still match), otherwise the one the agreement already holds.
pub fn hash_for(root: &Path, f: &Found, before: Option<Agreed>) -> u64 {
    let kept = before.map(|a| a.hash).unwrap_or(0);
    if f.size > FINGERPRINT_LIMIT {
        return kept;
    }
    let fresh = now_ms().saturating_sub(f.written) < AMBIGUOUS_MS;
    let unknown = before.is_some_and(|a| a.hash == 0 && a.size == f.size && a.written == f.written);
    if fresh || unknown {
        if let Ok(bytes) = std::fs::read(root.join(&f.path)) {
            return fingerprint(&bytes);
        }
    }
    kept
}

/// The file's path inside the folder, from its id: the reverse of [`Found::id`] for the files this device has.
pub fn path_of(files: &[Found], key: &FolderKey, id: &OpaqueId) -> Option<PathBuf> {
    files.iter().find(|f| &f.id(key) == id).map(|f| PathBuf::from(&f.path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("rf-sync-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("sub")).unwrap();
        p
    }

    #[test]
    fn a_folder_is_listed_with_slashes_and_no_bookkeeping() {
        let root = temp("list");
        std::fs::write(root.join("a.txt"), b"one").unwrap();
        std::fs::write(root.join("sub").join("b.txt"), b"two").unwrap();
        std::fs::write(root.join("half.part"), b"x").unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(root.join(".git").join("config"), b"x").unwrap();

        let found = list(&root).unwrap();
        let paths: Vec<_> = found.iter().map(|f| f.path.clone()).collect();
        assert_eq!(paths, vec!["a.txt".to_string(), "sub/b.txt".to_string()]);
        assert_eq!(found[1].size, 3);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_same_folder_gives_the_same_ids_on_another_machine() {
        let root = temp("ids");
        std::fs::write(root.join("a.txt"), b"one").unwrap();
        let key = FolderKey::from_bytes([1u8; 32]);
        let found = list(&root).unwrap();
        assert_eq!(found[0].id(&key), key.id_of("a.txt"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
