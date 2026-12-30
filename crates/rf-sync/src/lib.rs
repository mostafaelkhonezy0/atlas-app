//! The shared folder: the same folder on more than one machine, with nothing readable leaving the device.
//!
//! What the server holds is a list of opaque ids, each with an encrypted blob. An id is a keyed hash of the file's path inside the
//! folder, so the server cannot tell a name, a folder, or how deep a file sits; a blob is the file's own bytes sealed with the
//! folder key, so the server cannot read a byte of it. The key never leaves the devices: it is made once, when the folder is shared,
//! and travels to another device as a share code the person carries by hand.
//!
//! The crate is the part both platforms share: paths, ids, the index, the plan and the transport. Windows and Linux differ in where
//! the folder lives and in how a file's change is noticed, and neither of those is here.

pub mod ids;
pub mod cloudflare;
pub mod engine;
pub mod seal;
pub mod index;
pub mod plan;
pub mod transport;
pub mod tree;

pub use ids::{FolderKey, OpaqueId};
pub use index::{Entry, Index};
pub use plan::{Action, Plan};
pub use transport::{Memory, Transport};

/// What a sync run did, for the window that shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// Files whose content went up.
    pub sent: usize,
    /// Files whose content came down.
    pub taken: usize,
    /// Files removed on both sides because one side removed them.
    pub removed: usize,
    /// Files that were left alone because both sides changed them (the person picks).
    pub conflicts: usize,
}

impl Outcome {
    pub fn total(&self) -> usize {
        self.sent + self.taken + self.removed + self.conflicts
    }
}
