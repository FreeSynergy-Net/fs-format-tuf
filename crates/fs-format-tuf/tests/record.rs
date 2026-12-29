//! Rows of the forward-only rule of a kept record.

use std::num::NonZeroU64;

use fs_format_tuf::TufRecord;

fn n(v: u64) -> NonZeroU64 {
    NonZeroU64::new(v).expect("a version is above zero")
}

fn record(root: u64, timestamp: u64, snapshot: u64, targets: u64) -> TufRecord {
    TufRecord {
        root_bytes: b"root".to_vec(),
        root: n(root),
        timestamp: n(timestamp),
        snapshot: n(snapshot),
        targets: n(targets),
    }
}

#[test]
fn an_equal_or_higher_record_follows() {
    let old = record(2, 5, 5, 5);
    assert!(record(2, 5, 5, 5).follows(&old));
    assert!(record(2, 6, 5, 7).follows(&old));
}

#[test]
fn a_lower_root_or_targets_never_follows() {
    let old = record(2, 5, 5, 5);
    assert!(!record(1, 9, 9, 9).follows(&old));
    assert!(!record(3, 9, 9, 4).follows(&old));
}

#[test]
fn a_lower_timestamp_follows_only_with_a_higher_root() {
    let old = record(2, 5, 5, 5);
    assert!(!record(2, 4, 5, 5).follows(&old));
    assert!(record(3, 1, 1, 5).follows(&old));
}
