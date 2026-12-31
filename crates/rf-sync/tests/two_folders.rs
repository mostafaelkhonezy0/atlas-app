//! Two folders on disk and one server between them: the whole run the app makes, with none of the app.
//!
//! The engine's own tests use a folder in a map; this one uses two real folders, so the path a file has on one machine is the path
//! it takes on the other, and the server is read the way the app reads it. It is the test that would have caught a file arriving
//! without a name.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rf_sync::engine::{self, Files};
use rf_sync::ids::{FolderKey, OpaqueId};
use rf_sync::index::Agreed;
use rf_sync::plan::Plan;
use rf_sync::transport::{Memory, Transport};
use rf_sync::tree::{self, Found};

/// A shared folder on this machine, as the app hands it to the engine.
struct Dir {
    root: PathBuf,
    files: Vec<Found>,
    key: FolderKey,
}

impl Dir {
    fn open(root: &Path, key: &FolderKey) -> Dir {
        Dir { root: root.to_path_buf(), files: tree::list(root).unwrap(), key: key.clone() }
    }
    fn at(&self, id: &OpaqueId) -> Option<PathBuf> {
        tree::path_of(&self.files, &self.key, id).map(|rel| self.root.join(rel))
    }
}

impl Files for Dir {
    fn path_of(&self, id: &OpaqueId) -> Option<PathBuf> {
        self.at(id)
    }
    fn rel_of(&self, id: &OpaqueId) -> Option<String> {
        tree::path_of(&self.files, &self.key, id).map(|rel| rel.to_string_lossy().replace('\\', "/"))
    }
    fn read(&self, id: &OpaqueId) -> anyhow::Result<Vec<u8>> {
        let path = self.at(id).ok_or_else(|| anyhow::anyhow!("no such file in the folder"))?;
        Ok(std::fs::read(path)?)
    }
    fn write_at(&self, rel: &str, bytes: &[u8]) -> anyhow::Result<()> {
        let full = rel.split('/').fold(self.root.clone(), |p, part| p.join(part));
        if let Some(parent) = full.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        Ok(std::fs::write(full, bytes)?)
    }
    fn remove(&self, id: &OpaqueId) -> anyhow::Result<()> {
        if let Some(path) = self.at(id) {
            let _ = std::fs::remove_file(path);
        }
        Ok(())
    }
    fn written(&self, id: &OpaqueId) -> Option<i64> {
        self.at(id)
            .and_then(|p| std::fs::metadata(p).ok())
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
    }
}

fn key() -> FolderKey {
    FolderKey::from_bytes([5u8; 32])
}

fn temp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("rf-sync-two-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// One run on one device, the same steps `share_folder::sync_now` makes: read the agreement, list the folder, plan, run, and keep
/// what the two sides now agree on.
fn sync(
    root: &Path,
    key: &FolderKey,
    agreed: &mut BTreeMap<OpaqueId, Agreed>,
    server: &Memory,
    device: &str,
    now: i64,
) -> rf_sync::Outcome {
    let dir = Dir::open(root, key);
    let folder_id = key.folder_id();
    let remote = server.index(&folder_id).unwrap();
    let locals = tree::locals(root, key, &dir.files, agreed);
    let gone: BTreeMap<OpaqueId, Agreed> =
        agreed.iter().filter(|(id, _)| !locals.contains_key(*id)).map(|(id, a)| (id.clone(), *a)).collect();
    let plan = Plan::make(&locals, &remote, &gone, now, device);
    let out = engine::run(&plan, key, &folder_id, &dir, server, device, now).unwrap();
    let remote = server.index(&folder_id).unwrap();
    let before = agreed.clone();
    agreed.clear();
    for f in &Dir::open(root, key).files {
        let id = f.id(key);
        if let Some(entry) = remote.get(&id) {
            let hash = tree::hash_for(root, f, before.get(&id).copied());
            agreed.insert(id, Agreed { version: entry.version, size: f.size, written: f.written, hash });
        }
    }
    out
}

#[test]
fn a_file_made_here_arrives_there_with_its_name_and_its_bytes() {
    let (a, b) = (temp("a1"), temp("b1"));
    let k = key();
    let server = Memory::default();
    let (mut agreed_a, mut agreed_b) = (BTreeMap::new(), BTreeMap::new());

    std::fs::create_dir_all(a.join("Photos").join("2026")).unwrap();
    std::fs::write(a.join("Photos").join("2026").join("holiday.jpg"), b"jpeg bytes").unwrap();

    assert_eq!(sync(&a, &k, &mut agreed_a, &server, "device-a", 1_000).sent, 1);
    let out = sync(&b, &k, &mut agreed_b, &server, "device-b", 2_000);
    assert_eq!(out.taken, 1, "the other device takes the file down");

    let landed = b.join("Photos").join("2026").join("holiday.jpg");
    assert_eq!(std::fs::read(&landed).unwrap(), b"jpeg bytes", "the file keeps its name and its folder");
}

#[test]
fn the_server_holds_no_name_and_no_readable_byte() {
    let (a, b) = (temp("a2"), temp("b2"));
    let k = key();
    let server = Memory::default();
    let (mut agreed_a, mut agreed_b) = (BTreeMap::new(), BTreeMap::new());
    std::fs::write(a.join("salary-secret.xlsx"), b"top secret numbers").unwrap();
    sync(&a, &k, &mut agreed_a, &server, "device-a", 1_000);
    sync(&b, &k, &mut agreed_b, &server, "device-b", 2_000);

    let folder = k.folder_id();
    for entry in server.index(&folder).unwrap().entries {
        let sealed_path = rf_sync::ids::unhex(&entry.path).unwrap();
        assert!(!contains(&sealed_path, b"salary"), "the path travels sealed");
        let blob = server.get(&folder, &entry.id).unwrap();
        assert!(!contains(&blob, b"top secret"), "the content travels sealed");
    }
    assert_eq!(std::fs::read(b.join("salary-secret.xlsx")).unwrap(), b"top secret numbers");
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn a_second_run_with_nothing_changed_does_nothing() {
    let (a, b) = (temp("a3"), temp("b3"));
    let k = key();
    let server = Memory::default();
    let (mut agreed_a, mut agreed_b) = (BTreeMap::new(), BTreeMap::new());
    std::fs::write(a.join("notes.txt"), b"one").unwrap();
    sync(&a, &k, &mut agreed_a, &server, "device-a", 1_000);
    sync(&b, &k, &mut agreed_b, &server, "device-b", 2_000);
    assert_eq!(sync(&a, &k, &mut agreed_a, &server, "device-a", 3_000).total(), 0, "no file is sent again");
    assert_eq!(sync(&b, &k, &mut agreed_b, &server, "device-b", 4_000).total(), 0);
}

#[test]
fn a_change_here_comes_down_there() {
    let (a, b) = (temp("a4"), temp("b4"));
    let k = key();
    let server = Memory::default();
    let (mut agreed_a, mut agreed_b) = (BTreeMap::new(), BTreeMap::new());
    std::fs::write(a.join("notes.txt"), b"one").unwrap();
    sync(&a, &k, &mut agreed_a, &server, "device-a", 1_000);
    sync(&b, &k, &mut agreed_b, &server, "device-b", 2_000);

    std::fs::write(a.join("notes.txt"), b"two").unwrap();
    assert_eq!(sync(&a, &k, &mut agreed_a, &server, "device-a", 3_000).sent, 1);
    assert_eq!(sync(&b, &k, &mut agreed_b, &server, "device-b", 4_000).taken, 1);
    assert_eq!(std::fs::read(b.join("notes.txt")).unwrap(), b"two");
}

#[test]
fn a_delete_here_deletes_there() {
    let (a, b) = (temp("a5"), temp("b5"));
    let k = key();
    let server = Memory::default();
    let (mut agreed_a, mut agreed_b) = (BTreeMap::new(), BTreeMap::new());
    std::fs::write(a.join("notes.txt"), b"one").unwrap();
    sync(&a, &k, &mut agreed_a, &server, "device-a", 1_000);
    sync(&b, &k, &mut agreed_b, &server, "device-b", 2_000);

    std::fs::remove_file(a.join("notes.txt")).unwrap();
    assert_eq!(sync(&a, &k, &mut agreed_a, &server, "device-a", 3_000).removed, 1, "the server follows the deletion");
    assert!(server.index(&k.folder_id()).unwrap().entries.is_empty());
    assert_eq!(sync(&b, &k, &mut agreed_b, &server, "device-b", 4_000).removed, 1, "and so does the other device");
    assert!(!b.join("notes.txt").exists(), "the file does not come back");
}

#[test]
fn both_sides_changing_the_same_file_is_a_conflict_and_nothing_is_lost() {
    let (a, b) = (temp("a6"), temp("b6"));
    let k = key();
    let server = Memory::default();
    let (mut agreed_a, mut agreed_b) = (BTreeMap::new(), BTreeMap::new());
    std::fs::write(a.join("notes.txt"), b"one").unwrap();
    sync(&a, &k, &mut agreed_a, &server, "device-a", 1_000);
    sync(&b, &k, &mut agreed_b, &server, "device-b", 2_000);

    std::fs::write(a.join("notes.txt"), b"from a").unwrap();
    std::fs::write(b.join("notes.txt"), b"from b").unwrap();
    sync(&a, &k, &mut agreed_a, &server, "device-a", 3_000);
    let out = sync(&b, &k, &mut agreed_b, &server, "device-b", 4_000);
    assert_eq!(out.conflicts, 1, "both sides moved: the person decides");
    assert_eq!(std::fs::read(b.join("notes.txt")).unwrap(), b"from b", "nothing is overwritten");
}
