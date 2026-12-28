# fs-format-tuf

The files of a TUF repository (root, timestamp, snapshot, targets) as a format package: the proofs of a delivery are gathered into one owned map, bounded by `limits`, and a transport answers `tough` only from that map. Foreign code (`tough`) is used unchanged. Whether a catalog file may be believed (chain, rollback, expiry) is decided by the operator `fs-operator-signature-tuf`, which uses this crate.

Licence: MIT OR Apache-2.0. Written with the help of an AI assistant (Claude).
