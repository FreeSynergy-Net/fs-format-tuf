//! Pattern: Value Object – what ONE check of a TUF delivery is asked, as plain values: the file, its name, the files of the chain
//! already gathered into one owned map, the trusted root, what was kept of the source, and now. Nothing here fetches, stores or decides:
//! the operator over this claim (the crate `fs-operator-signature-tuf`) says whether the file may be believed; the record it hands back
//! is kept by the caller, in the same unit as the acceptance.

use std::num::NonZeroU64;

use crate::Files;

/// What is kept of ONE source between checks: the newest root that was believed (as bytes) and the highest version of each role seen. It only
/// moves forward.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TufRecord {
    /// The newest root file that was believed, byte for byte. The next check starts from it.
    pub root_bytes: Vec<u8>,
    /// Version of that root.
    pub root: NonZeroU64,
    /// Highest `timestamp` version seen.
    pub timestamp: NonZeroU64,
    /// Highest `snapshot` version seen.
    pub snapshot: NonZeroU64,
    /// Highest `targets` version seen.
    pub targets: NonZeroU64,
}

impl TufRecord {
    /// True when `self` may replace `old` (the forward-only rule of a store): root and targets are not below, and timestamp and snapshot are
    /// not below unless the root is higher (a rotation of their keys may have reset them, TUF 5.3.11 fast-forward recovery; the check decides
    /// that, the store only sees a higher root).
    #[must_use]
    pub fn follows(&self, old: &TufRecord) -> bool {
        self.root >= old.root
            && self.targets >= old.targets
            && (self.root > old.root
                || (self.timestamp >= old.timestamp && self.snapshot >= old.snapshot))
    }
}

/// The question of one check: may `file` (named `name` in its source) be believed because the signed chain in `files` lists exactly its bytes?
#[derive(Debug, Clone)]
pub struct TufClaim {
    /// The name of the file in its source (looked up in the signed list of targets).
    pub name: String,
    /// The file itself.
    pub file: Vec<u8>,
    /// The files of the chain, gathered beforehand by [`crate::gather`]; unvouched bytes until the check has run.
    pub files: Files,
    /// The trusted `root.json` of the source (its record data); `None` = no root, the check refuses.
    pub trusted_root: Option<Vec<u8>>,
    /// What was kept of this source; `None` = first contact (a store that cannot be read is NOT `None`: the caller refuses before it asks).
    pub kept: Option<TufRecord>,
    /// Now, in seconds since the Unix epoch (UTC), handed in so that a check can be repeated.
    pub now: u64,
}
