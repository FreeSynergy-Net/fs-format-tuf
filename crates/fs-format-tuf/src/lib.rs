//! Pattern: Adapter – the files of a TUF repository (`root.json`, `timestamp.json`, `snapshot.json`, `targets.json`) read through `tough` (foreign code,
//! not changed by us): the delivery's proofs are gathered into ONE owned map of files, and a transport answers `tough` only from that map under the fixed fake
//! base of [`limits`]. This is the FORMAT half: it reads and bounds the metadata files; whether a catalog file may be believed (chain, rollback, expiry) is
//! the operator `fs-operator-signature-tuf`, which uses this crate.
//!
//! Honest limits: it fetches nothing (the delivery of the source answers the questions); delegated targets roles are not read; the limits of [`limits`] bound
//! every file.
#![deny(missing_docs)]

mod claim;
mod gather;
pub mod limits;
mod transport;

pub use claim::{TufClaim, TufRecord};
pub use gather::gather;
pub use transport::{Files, MapTransport};
