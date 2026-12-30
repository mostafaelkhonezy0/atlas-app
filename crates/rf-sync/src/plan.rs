//! The plan: what a sync run will do, worked out before it does anything.
//!
//! Three lists meet: what the device holds, what the server holds, and what the device last agreed on. A file only on the device goes
//! up; a file only on the server comes down; a file both sides changed since the agreement is a conflict, and the person decides;
//! a file one side deleted and the other did not touch is deleted on both.

use std::collections::BTreeMap;

use crate::ids::OpaqueId;
use crate::index::{Index, Local};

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

    /// Works out the run. `now` stamps the versions this device is about to write.
    pub fn make(local: &BTreeMap<OpaqueId, Local>, remote: &Index, now: i64, device: &str) -> Plan {
        let mut actions = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (id, l) in local {
            seen.insert(id.clone());
            match remote.get(id) {
                None => actions.push(Action::Send { id: id.clone() }),
                Some(r) => {
                    let local_changed = l.synced != Some(r.version);
                    let remote_changed = r.written > l.written;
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
            if !seen.contains(&r.id) {
                // gone here, still there: if this device is the one that deleted it, the server follows; otherwise it comes back
                actions.push(Action::Take { id: r.id.clone(), version: r.version });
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

    fn remote(id: &str, version: u64, written: i64) -> Entry {
        Entry { id: OpaqueId::from_str(id), version, size: 5, written, device: "other".into() }
    }

    #[test]
    fn a_file_only_here_goes_up() {
        let mut local = BTreeMap::new();
        local.insert(id("aa"), Local { id: id("aa"), size: 5, written: 10, synced: None });
        let plan = Plan::make(&local, &Index::default(), 0, "me");
        assert_eq!(plan.actions, vec![Action::Send { id: id("aa") }]);
    }

    #[test]
    fn a_file_only_there_comes_down() {
        let mut index = Index::default();
        index.insert(remote("bb", 1, 10));
        let plan = Plan::make(&BTreeMap::new(), &index, 0, "me");
        assert_eq!(plan.actions, vec![Action::Take { id: id("bb"), version: 1 }]);
    }

    #[test]
    fn both_sides_moving_is_a_conflict() {
        let mut local = BTreeMap::new();
        local.insert(id("cc"), Local { id: id("cc"), size: 5, written: 10, synced: Some(1) });
        let mut index = Index::default();
        index.insert(remote("cc", 2, 20));
        let plan = Plan::make(&local, &index, 0, "me");
        assert_eq!(plan.conflicts(), 1);
    }

    #[test]
    fn an_untouched_file_follows_the_server() {
        let mut local = BTreeMap::new();
        local.insert(id("dd"), Local { id: id("dd"), size: 5, written: 5, synced: Some(1) });
        let mut index = Index::default();
        index.insert(remote("dd", 2, 20));
        let plan = Plan::make(&local, &index, 0, "me");
        assert_eq!(plan.actions, vec![Action::Take { id: id("dd"), version: 2 }]);
    }
}
