//! The engine: a plan, run against a server and a folder.
//!
//! It reads and writes files through [`Files`] and talks to the server through [`Transport`], so it holds no path of its own and no
//! platform call: the Windows build and the Linux build hand it the same two things and get the same run. Content is sealed before
//! it goes up and opened after it comes down, so neither the transport nor the engine ever sees a plain byte leave the device.

use anyhow::Result;

use crate::ids::{FolderKey, OpaqueId};
use crate::plan::{Action, Plan};
use crate::seal::{open, seal};
use crate::transport::Transport;

/// The folder as the engine sees it: a path per opaque id, and the bytes at that path. Both platforms implement this the same way,
/// over `std::fs`.
pub trait Files {
    /// Where the file with this id lives, as the platform spells paths.
    fn path_of(&self, id: &OpaqueId) -> Option<std::path::PathBuf>;
    fn read(&self, id: &OpaqueId) -> Result<Vec<u8>>;
    fn write(&self, id: &OpaqueId, bytes: &[u8]) -> Result<()>;
    fn remove(&self, id: &OpaqueId) -> Result<()>;
    /// When the file was last written, in milliseconds since the epoch.
    fn written(&self, id: &OpaqueId) -> Option<i64>;
}

/// Runs the plan. Conflicts are left alone and counted; everything else is done and counted.
pub fn run(
    plan: &Plan,
    folder: &FolderKey,
    folder_id: &OpaqueId,
    files: &dyn Files,
    transport: &dyn Transport,
    device: &str,
    now: i64,
) -> Result<crate::Outcome> {
    let mut outcome = crate::Outcome::default();
    for action in &plan.actions {
        match action {
            Action::Same { .. } => {}
            Action::Send { id } => {
                let plain = files.read(id)?;
                let index = transport.index(folder_id)?;
                let version = index.get(id).map(|e| e.version + 1).unwrap_or(1);
                let sealed = seal(folder, id, version, &plain)?;
                transport.put(folder_id, id, &sealed, device, now)?;
                outcome.sent += 1;
            }
            Action::Take { id, version } => {
                let sealed = transport.get(folder_id, id)?;
                let plain = open(folder, id, *version, &sealed)?;
                files.write(id, &plain)?;
                outcome.taken += 1;
            }
            Action::RemoveHere { id } => {
                files.remove(id)?;
                outcome.removed += 1;
            }
            Action::RemoveThere { id, .. } => {
                transport.delete(folder_id, id)?;
                outcome.removed += 1;
            }
            Action::Conflict { .. } => outcome.conflicts += 1,
        }
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::Memory;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    struct Folder {
        bytes: Mutex<BTreeMap<String, Vec<u8>>>,
    }

    impl Folder {
        fn new() -> Folder {
            Folder { bytes: Mutex::new(BTreeMap::new()) }
        }
    }

    impl Files for Folder {
        fn path_of(&self, id: &OpaqueId) -> Option<std::path::PathBuf> {
            Some(std::path::PathBuf::from(id.as_str()))
        }
        fn read(&self, id: &OpaqueId) -> Result<Vec<u8>> {
            self.bytes.lock().unwrap().get(id.as_str()).cloned().ok_or_else(|| anyhow::anyhow!("gone"))
        }
        fn write(&self, id: &OpaqueId, bytes: &[u8]) -> Result<()> {
            self.bytes.lock().unwrap().insert(id.as_str().to_string(), bytes.to_vec());
            Ok(())
        }
        fn remove(&self, id: &OpaqueId) -> Result<()> {
            self.bytes.lock().unwrap().remove(id.as_str());
            Ok(())
        }
        fn written(&self, _: &OpaqueId) -> Option<i64> {
            Some(0)
        }
    }

    fn key() -> FolderKey {
        FolderKey::from_bytes([9u8; 32])
    }

    #[test]
    fn a_file_sent_up_comes_down_whole_on_another_device() {
        let (folder, id) = (key().folder_id(), key().id_of("notes.txt"));
        let here = Folder::new();
        here.write(&id, b"hello").unwrap();
        let server = Memory::default();

        let plan = Plan { actions: vec![Action::Send { id: id.clone() }] };
        let out = run(&plan, &key(), &folder, &here, &server, "a", 1).unwrap();
        assert_eq!(out.sent, 1);

        let there = Folder::new();
        let plan = Plan { actions: vec![Action::Take { id: id.clone(), version: 1 }] };
        let out = run(&plan, &key(), &folder, &there, &server, "b", 2).unwrap();
        assert_eq!(out.taken, 1);
        assert_eq!(there.read(&id).unwrap(), b"hello");
    }

    #[test]
    fn the_server_only_ever_holds_sealed_bytes() {
        let (folder, id) = (key().folder_id(), key().id_of("secret.txt"));
        let here = Folder::new();
        here.write(&id, b"top secret").unwrap();
        let server = Memory::default();
        let plan = Plan { actions: vec![Action::Send { id: id.clone() }] };
        run(&plan, &key(), &folder, &here, &server, "a", 1).unwrap();
        let stored = server.get(&folder, &id).unwrap();
        assert!(!stored.windows(6).any(|w| w == b"secret"));
    }
}
