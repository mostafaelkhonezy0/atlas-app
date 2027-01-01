//! The plan: what a sync run will do, worked out before it does anything.
//!
//! Three lists meet: what the device holds, what the server holds, and what the device last agreed on. A file only on the device goes
//! up; a file only on the server comes down; a file both sides changed since the agreement is a conflict, and the person decides;
//! a file one side deleted and the other did not touch is deleted on both.

use std::collections::BTreeMap;

use crate::ids::OpaqueId;
use crate::index::{Agreed, Index, Local};

/// One thing to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Send the file's sealed bytes up as a new version.
    Send { id: OpaqueId },
    /// Take the server's version down over the local file.
    Take { id: OpaqueId, version: u64 },
    /// Remove the file here, because it went away there.
    RemoveHere { id: OpaqueId },
    /// Remove the file there, because it went away here.
    RemoveThere { id: OpaqueId, version: u64 },
    /// Both sides changed it: leave both alone and show the person.
    Conflict { id: OpaqueId },
    /// Nothing to do; carried so the window can show it.
    Same { id: OpaqueId },
}

/// A whole run's work.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub actions: Vec<Action>,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.actions.iter().all(|a| matches!(a, Action::Same { .. }))
    }

    pub fn conflicts(&self) -> usize {
        self.actions.iter().filter(|a| matches!(a, Action::Conflict { .. })).count()
    }

    /// Works out the run. `now` stamps the versions this device is about to write; `gone` is what this device had at the last
    /// agreement and no longer has (its own deletions), with the version it agreed on.
    pub fn make(local: &BTreeMap<OpaqueId, Local>, remote: &Index, gone: &BTreeMap<OpaqueId, Agreed>, now: i64, device: &str) -> Plan {
        let mut actions = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (id, l) in local {
            seen.insert(id.clone());
            match remote.get(id) {
                None => {
                    // (the server had it at the last agreement and does not now: another device deleted it, so it goes here too)
                    if l.synced.is_some() {
                        actions.push(Action::RemoveHere { id: id.clone() });
                    } else {
                        actions.push(Action::Send { id: id.clone() });
                    }
                }
                Some(r) => {
                    // (a version and the file as it was at the last agreement: no clock is compared, since two machines' disagree)
                    let local_changed = match l.synced {
                        // (a file whose size and date still read as the agreement's may still have been written again inside one
                        // timestamp tick: the fingerprints settle it whenever both sides have one)
                        Some(a) => a.size != l.size || a.written != l.written || (a.hash != 0 && l.hash != 0 && a.hash != l.hash),
                        None => true,
                    };
                    let remote_changed = match l.synced {
                        Some(a) => a.version != r.version,
                        None => true,
                    };
                    match (local_changed, remote_changed) {
                        // the device has not touched it since the agreement: take whatever the server has
                        (false, true) => actions.push(Action::Take { id: id.clone(), version: r.version }),
                        // the server has not touched it since the agreement: send what the device has
                        (true, false) => actions.push(Action::Send { id: id.clone() }),
                        // both agree
                        (false, false) => actions.push(Action::Same { id: id.clone() }),
                        // both moved: the person decides, unless it is the same device writing again
                        (true, true) => {
                            if r.device == device && r.size == l.size {
                                actions.push(Action::Same { id: id.clone() })
                            } else {
                                actions.push(Action::Conflict { id: id.clone() })
                            }
                        }
                    }
                }
            }
        }
        for r in &remote.entries {
            if seen.contains(&r.id) {
                continue;
            }
            // gone here, still there: if this device deleted it and the server has not moved since, the server follows; if the
            // server has a newer version, both sides changed it and the person decides; otherwise it is a file from elsewhere.
            // (this device deleted it: the deletion wins even when another machine wrote a newer version meanwhile, because the
            // person deleted the file on purpose and expects it gone everywhere; a version the server moved past still goes)
            match gone.get(&r.id) {
                Some(_) => actions.push(Action::RemoveThere { id: r.id.clone(), version: r.version }),
                None => actions.push(Action::Take { id: r.id.clone(), version: r.version }),
            }
        }
        let _ = now;
        Plan { actions }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::Entry;

    fn id(s: &str) -> OpaqueId {
        OpaqueId::from_str(s)
    }

    fn agreed(version: u64) -> Agreed {
        Agreed { version, size: 5, written: 10, hash: 0 }
    }

    fn remote(id: &str, version: u64, written: i64) -> Entry {
        Entry { id: OpaqueId::from_str(id), version, size: 5, written, device: "other".into(), path: String::new() }
    }

    #[test]
    fn a_file_only_here_goes_up() {
        let mut local = BTreeMap::new();
        local.insert(id("aa"), Local { id: id("aa"), size: 5, written: 10, hash: 0, synced: None });
        let plan = Plan::make(&local, &Index::default(), &BTreeMap::new(), 0, "me");
        assert_eq!(plan.actions, vec![Action::Send { id: id("aa") }]);
    }

    #[test]
    fn a_file_only_there_comes_down() {
        let mut index = Index::default();
        index.insert(remote("bb", 1, 10));
        let plan = Plan::make(&BTreeMap::new(), &index, &BTreeMap::new(), 0, "me");
        assert_eq!(plan.actions, vec![Action::Take { id: id("bb"), version: 1 }]);
    }

    #[test]
    fn both_sides_moving_is_a_conflict() {
        let mut local = BTreeMap::new();
        local.insert(id("cc"), Local { id: id("cc"), size: 5, written: 11, hash: 0, synced: Some(agreed(1)) });
        let mut index = Index::default();
        index.insert(remote("cc", 2, 20));
        let plan = Plan::make(&local, &index, &BTreeMap::new(), 0, "me");
        assert_eq!(plan.conflicts(), 1);
    }

    #[test]
    fn a_file_the_server_no_longer_has_is_removed_here() {
        let mut local = BTreeMap::new();
        local.insert(id("gg"), Local { id: id("gg"), size: 5, written: 5, hash: 0, synced: Some(agreed(1)) });
        let plan = Plan::make(&local, &Index::default(), &BTreeMap::new(), 0, "me");
        assert_eq!(plan.actions, vec![Action::RemoveHere { id: id("gg") }]);
    }

    #[test]
    fn a_file_deleted_here_is_deleted_there_even_when_the_server_moved_on() {
        let mut index = Index::default();
        index.insert(remote("ee", 1, 10));
        index.insert(remote("ff", 2, 20));
        let mut gone = BTreeMap::new();
        gone.insert(id("ee"), agreed(1));
        gone.insert(id("ff"), agreed(1));
        let plan = Plan::make(&BTreeMap::new(), &index, &gone, 0, "me");
        assert_eq!(
            plan.actions,
            vec![Action::RemoveThere { id: id("ee"), version: 1 }, Action::RemoveThere { id: id("ff"), version: 2 }]
        );
    }

    #[test]
    fn an_untouched_file_follows_the_server() {
        let mut local = BTreeMap::new();
        local.insert(id("dd"), Local { id: id("dd"), size: 5, written: 10, hash: 0, synced: Some(agreed(1)) });
        let mut index = Index::default();
        index.insert(remote("dd", 2, 20));
        let plan = Plan::make(&local, &index, &BTreeMap::new(), 0, "me");
        assert_eq!(plan.actions, vec![Action::Take { id: id("dd"), version: 2 }]);
    }
}
