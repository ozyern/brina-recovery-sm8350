use brina_lp::{read, regroup};
use std::path::PathBuf;

/// The first 405504 bytes of the super partition of a OnePlus 9 Pro whose
/// partitions fastbootd made: every one of them, of both slots, in the
/// "default" group, so update_engine failed to add slot b's partitions as
/// duplicates.
fn fixture(name: &str) -> PathBuf {
    let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/lemonadep-default-group.bin")).unwrap();
    let path = std::env::temp_dir().join(format!("brina-lp-regroup-{name}-{}", std::process::id()));
    std::fs::write(&path, data).unwrap();
    path
}

#[test]
fn the_slot_installed_to_gets_its_partitions_back_in_its_group() {
    let path = fixture("b");
    let before = read(&path, 0).unwrap();
    let group = |md: &brina_lp::Metadata, name: &str| md.groups[md.partition(name).unwrap().group].name.clone();
    assert_eq!(group(&before, "my_bigball_b"), "default");

    let moved = regroup(&path, "_b").unwrap();
    assert_eq!(moved.len(), 15, "{moved:?}");
    assert!(moved.iter().all(|n| n.ends_with("_b")));
    for slot in 0..3 {
        let after = read(&path, slot).unwrap();
        assert!(after.damaged.is_empty(), "slot {slot}: {:?}", after.damaged);
        for p in after.partitions.iter().filter(|p| p.name.ends_with("_b")) {
            assert_eq!(after.groups[p.group].name, "qti_dynamic_partitions_b", "slot {slot}: {}", p.name);
        }
    }
    let after = read(&path, 0).unwrap();
    assert_eq!(group(&after, "system_a"), "default", "only the slot asked for");
    for (b, a) in before.partitions.iter().zip(&after.partitions) {
        assert_eq!((&b.name, &b.extents, b.attributes), (&a.name, &a.extents, a.attributes), "only groups change");
    }
    assert!(regroup(&path, "_b").unwrap().is_empty(), "done once");

    // update_engine renames the running slot's partitions for the other,
    // keeping their groups, so the running slot's need theirs too.
    assert_eq!(regroup(&path, "_a").unwrap().len(), 15);
    for slot in 0..3 {
        let after = read(&path, slot).unwrap();
        assert!(after.damaged.is_empty());
        for p in &after.partitions {
            let own = if p.name.ends_with("_a") { "qti_dynamic_partitions_a" } else { "qti_dynamic_partitions_b" };
            assert_eq!(after.groups[p.group].name, own, "slot {slot}: {}", p.name);
        }
    }
    std::fs::remove_file(path).unwrap();
}
