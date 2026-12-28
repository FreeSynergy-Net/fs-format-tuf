# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version of this repository (written with AI help: Claude Sonnet 5.5): the files of a TUF repository (`root.json`, `timestamp.json`, `snapshot.json`, `targets.json`) read through `tough` (foreign code, unchanged): `gather` collects the proofs of a delivery into ONE owned map under bounded sizes (`limits`), and `MapTransport` answers `tough` only from that map. Split from the former `fs-signing-tuf` 0.2.0 (the lineage of `fs-lib-tuf`); the chain check is the operator crate `fs-operator-signature-tuf`.
