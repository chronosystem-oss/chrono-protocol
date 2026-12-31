/*
 * chrono-protocol
 * partition_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/13.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! State parts: every key has an owner, parts reassemble to the same
//! state, a partial evaluation matches a whole one, and missing parts fail closed.
//! Dummy states only; buffers are never printed.
use super::partition::*;
use super::selected_group_tests::{add_group, pair, route};
use super::*;

fn compact(state: &Snapshot) -> Vec<u8> {
    state.encode_compact_secret().unwrap()
}

/// Alice with two groups (55, 56), a sealed mailbox key and two spare KeyPackages.
fn rich() -> (Snapshot, Snapshot) {
    let (alice, bob) = pair();
    let (alice, bob) = add_group(alice, bob, 56);
    let (alice, _) = alice.rotate_sealed_key(&[7; 16]).unwrap();
    let alice = evaluate(&alice, Operation::KeyPackage).unwrap().next;
    let alice = evaluate(&alice, Operation::KeyPackage).unwrap().next;
    (alice, bob)
}

fn input(container: &[u8], keep_key_packages: bool, keep: &[u8]) -> Vec<u8> {
    let parts = read_container(container).unwrap();
    let groups: Vec<(Vec<u8>, Vec<u8>)> = parts
        .groups
        .iter()
        .filter(|(id, _)| keep.contains(&id[0]))
        .map(|(id, bytes)| (id.clone(), bytes.to_vec()))
        .collect();
    let inventory = if keep_key_packages {
        parts.key_packages.as_deref().map(|v| v.as_slice())
    } else {
        None
    };
    write_container(&parts.core, inventory, &groups).unwrap()
}

#[test]
fn every_key_of_a_used_state_has_an_owner() {
    let (alice, bob) = rich();
    let sent = evaluate_in_group(
        &alice,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: b"m".to_vec(),
        },
    )
    .unwrap();
    for state in [&alice, &bob, &sent.prepared.next] {
        for (key, _) in state.kv.iter() {
            assert!(classify(key).is_ok(), "an unowned storage key");
        }
    }
    let groups: std::collections::BTreeSet<Vec<u8>> = alice
        .kv
        .iter()
        .filter_map(|(key, _)| match classify(key).unwrap() {
            Owner::Group(id) => Some(id),
            _ => None,
        })
        .collect();
    assert!(groups == [vec![55; 16], vec![56; 16]].into_iter().collect());
    assert!(alice
        .kv
        .iter()
        .any(|(key, _)| classify(key).unwrap() == Owner::KeyPackages));
}

#[test]
fn unknown_and_never_written_labels_fail_closed() {
    for key in [
        b"Unknown{}\x00\x01".to_vec(),
        b"EncryptionKeyPair\"x\"\x00\x01".to_vec(),
        b"Psk{}\x00\x01".to_vec(),
        b"SafeTapPastEpochs".to_vec(),
        b"Tree{\"value\":{\"vec\":[]}}\x00\x01".to_vec(),
    ] {
        assert!(classify(&key).is_err());
    }
}

#[test]
fn all_parts_reassemble_to_the_same_bytes() {
    let (alice, _) = rich();
    let container = split_all(&alice).unwrap();
    let parts = read_container(&container).unwrap();
    assert!(parts.key_packages.is_some() && parts.groups.len() == 2 && parts.deleted.is_empty());
    let (assembled, shape) = assemble(&input(&container, true, &[55, 56])).unwrap();
    assert!(shape.has_key_packages() && shape.has_all_groups());
    assert!(compact(&assembled) == compact(&alice));
}

#[test]
fn a_group_operation_with_only_its_part_matches_the_whole_state() {
    let (alice, bob) = rich();
    let container = split_all(&alice).unwrap();
    let (partial, shape) = assemble(&input(&container, false, &[55])).unwrap();
    assert!(!shape.has_key_packages() && shape.has_group(&[55; 16]) && !shape.has_all_groups());
    let sent = evaluate_in_group(
        &partial,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: b"part".to_vec(),
        },
    )
    .unwrap();
    let received = evaluate_in_group(
        &bob,
        &[55; 16],
        Operation::ReceiveBound {
            binding: sent.effective_binding.unwrap(),
            wire: sent.prepared.wire.unwrap(),
        },
    )
    .unwrap();
    assert!(received.prepared.plaintext.as_deref() == Some(b"part".as_slice()));
    let output = read_container(&split_output(&sent.prepared.next, &shape).unwrap()).unwrap();
    assert!(output.key_packages.is_none() && output.deleted.is_empty());
    assert!(
        output
            .groups
            .iter()
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>()
            == vec![vec![55; 16]]
    );

    // Writing the parts back next to the untouched ones gives the state a whole evaluation reaches.
    let whole = evaluate_in_group(
        &alice,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: b"part".to_vec(),
        },
    )
    .unwrap();
    let mut groups: Vec<(Vec<u8>, Vec<u8>)> = output
        .groups
        .iter()
        .map(|(id, b)| (id.clone(), b.to_vec()))
        .collect();
    let before = read_container(&container).unwrap();
    groups.extend(
        before
            .groups
            .iter()
            .filter(|(id, _)| id[0] == 56)
            .map(|(id, b)| (id.clone(), b.to_vec())),
    );
    let (merged, _) = assemble(
        &write_container(
            &output.core,
            before.key_packages.as_deref().map(|v| v.as_slice()),
            &groups,
        )
        .unwrap(),
    )
    .unwrap();
    assert!(merged.revision == whole.prepared.next.revision);
    assert!(merged.kv.len() == whole.prepared.next.kv.len());
}

#[test]
fn a_group_that_was_not_passed_cannot_be_used_or_overwritten() {
    let (alice, _) = rich();
    let container = split_all(&alice).unwrap();
    let (partial, _) = assemble(&input(&container, false, &[55])).unwrap();
    assert!(evaluate_in_group(
        &partial,
        &[56; 16],
        Operation::SendBound {
            binding: route(56),
            body: b"x".to_vec()
        }
    )
    .is_err());
}

#[test]
fn one_group_is_inspected_from_its_own_part() {
    let (alice, _) = rich();
    let updated = evaluate_in_group(&alice, &[56; 16], Operation::Update)
        .unwrap()
        .prepared
        .next;
    let container = split_all(&updated).unwrap();
    let (revision, all) = updated.inspect_groups().unwrap();
    assert_eq!(all.len(), 2);
    for id in [55u8, 56] {
        let (partial, _) = assemble(&input(&container, false, &[id])).unwrap();
        let (seen, group) = partial.inspect_group(&[id; 16]).unwrap();
        let whole = all.iter().find(|group| group.group_id == [id; 16]).unwrap();
        assert_eq!(seen, revision);
        assert_eq!(group.group_id, whole.group_id);
        assert_eq!(group.epoch, whole.epoch);
        assert_eq!(group.pending_commit, id == 56);
        assert_eq!(group.pending_commit, whole.pending_commit);
        let other = if id == 55 { 56 } else { 55 };
        assert!(matches!(
            partial.inspect_group(&[other; 16]),
            Err(Error::StateUnavailable)
        ));
    }
    for unknown in [&[57u8; 16][..], &[0; 16], &[55; 15], &[]] {
        assert!(matches!(
            updated.inspect_group(unknown),
            Err(Error::StateUnavailable)
        ));
    }
}

/// Alice with one real group and `count` pins in total. The added pins have no group state:
/// only the count is under test.
fn pinned(count: usize) -> Snapshot {
    let (mut alice, _) = pair();
    let template = alice.known_groups.first().unwrap().clone();
    let mut pins = alice.known_groups.to_vec();
    for number in pins.len()..count {
        let mut pin = template.clone();
        pin.group_id = vec![200; 16];
        pin.group_id[..8].copy_from_slice(&(number as u64).to_be_bytes());
        pins.push(pin);
    }
    alice.known_groups = pins.into();
    alice.refresh_known_groups_json_len().unwrap();
    alice
}

#[test]
fn the_group_limit_is_the_same_for_opening_storing_and_parts() {
    let carol = Snapshot::bootstrap(&super::selected_group_tests::identity(9)).unwrap();
    let package = evaluate(&carol, Operation::KeyPackage)
        .unwrap()
        .wire
        .unwrap();
    let open = |base: &Snapshot| {
        evaluate_pinned(
            base,
            Operation::Open {
                group_id: vec![99; 16],
                peer_identity: carol.public_identity().0.to_vec(),
                key_package: package.clone(),
            },
            carol.public_identity().1,
        )
    };
    let last = open(&pinned(MAX_CONVERSATIONS - 1)).unwrap().next;
    assert_eq!(last.known_groups.len(), MAX_CONVERSATIONS);
    let reopened = Snapshot::decode_secret(&compact(&last)).unwrap();
    assert_eq!(reopened.known_groups.len(), MAX_CONVERSATIONS);
    assert!(matches!(open(&reopened), Err(Error::InvalidInput)));
    assert!(matches!(
        crate::roster::roster_open(&reopened, &[98; 16], &[]),
        Err(Error::InvalidInput)
    ));
    let above = pinned(MAX_CONVERSATIONS + 1);
    assert!(Snapshot::decode_secret(&compact(&above)).is_err());
    let parts = read_container(&split_all(&above).unwrap()).unwrap();
    assert!(assemble(&write_container(&parts.core, None, &[]).unwrap()).is_err());
}

#[test]
fn key_package_writes_need_the_inventory() {
    let (alice, _) = rich();
    let container = split_all(&alice).unwrap();
    let (without, shape) = assemble(&input(&container, false, &[])).unwrap();
    let generated = evaluate(&without, Operation::KeyPackage).unwrap().next;
    assert!(
        split_output(&generated, &shape).is_err(),
        "would replace the inventory with one package"
    );
    let (with, shape) = assemble(&input(&container, true, &[])).unwrap();
    let generated = evaluate(&with, Operation::KeyPackage).unwrap().next;
    let output = read_container(&split_output(&generated, &shape).unwrap()).unwrap();
    assert!(output.key_packages.is_some() && output.groups.is_empty());
}

#[test]
fn retiring_a_group_lists_it_as_deleted_and_removes_its_past_epoch_record() {
    let (alice, _) = rich();
    let container = split_all(&alice).unwrap();
    let (partial, shape) = assemble(&input(&container, false, &[55, 56])).unwrap();
    let retired = partial
        .retire_group(&GroupRetirementRequest {
            group_id: vec![55; 16],
            replacement_group_id: vec![56; 16],
            expected_epoch: 1,
        })
        .unwrap();
    assert!(
        !retired
            .kv
            .iter()
            .any(|(key, _)| classify(key).ok() == Some(Owner::Group(vec![55; 16]))),
        "no record outlives its group"
    );
    let output = read_container(&split_output(&retired, &shape).unwrap()).unwrap();
    assert!(output.deleted == vec![vec![55; 16]]);
    assert!(
        output
            .groups
            .iter()
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>()
            == vec![vec![56; 16]]
    );
}

#[test]
fn malformed_or_misfiled_containers_are_rejected() {
    let (alice, _) = rich();
    let container = split_all(&alice).unwrap();
    let parts = read_container(&container).unwrap();
    // A group's entries filed under another pinned group id.
    let swapped = vec![(vec![56; 16], parts.groups[0].1.to_vec())];
    assert!(assemble(&write_container(&parts.core, None, &swapped).unwrap()).is_err());
    // A group that is not pinned.
    let foreign = vec![(vec![99; 16], parts.groups[0].1.to_vec())];
    assert!(assemble(&write_container(&parts.core, None, &foreign).unwrap()).is_err());
    // Truncation and an output-only deletion list.
    assert!(assemble(&container[..container.len() - 1]).is_err());
    assert!(assemble(&split_output(&alice, &assemble(&container).unwrap().1).unwrap()).is_ok());
    assert!(assemble(b"STMLSPT1").is_err());
}

#[test]
fn a_leftover_past_epoch_record_of_a_deleted_group_does_not_block_splitting() {
    // Earlier versions left `SafeTapPastEpochs ‖ gid` behind when a group was deleted.
    let (alice, _) = rich();
    let mut leftover = alice.clone();
    leftover.kv.insert(
        [b"SafeTapPastEpochs".as_slice(), &[77; 16]].concat(),
        vec![0u8; 16].into(),
    );
    let parts = read_container(&split_all(&leftover).unwrap()).unwrap();
    assert!(
        parts.groups.iter().all(|(id, _)| id[0] != 77),
        "the leftover is dropped, not filed"
    );
    // Secrets of a group without a pin still fail closed.
    let mut stray = alice.clone();
    let (key, value) = alice
        .kv
        .iter()
        .find(|(key, _)| key.starts_with(b"GroupContext"))
        .map(|(k, v)| (k.clone(), v.clone()))
        .unwrap();
    let foreign = String::from_utf8_lossy(&key).replace(
        &format!("{:?}", vec![55u8; 16]).replace(' ', ""),
        &format!("{:?}", vec![88u8; 16]).replace(' ', ""),
    );
    stray.kv.insert(foreign.into_bytes(), value);
    assert!(split_all(&stray).is_err());
}

#[test]
fn an_empty_group_part_is_rejected_instead_of_reading_as_a_deletion() {
    let (alice, _) = rich();
    let parts = read_container(&split_all(&alice).unwrap()).unwrap();
    let empty = b"STMLSK01\x00\x00\x00\x00".to_vec();
    assert!(
        assemble(&write_container(&parts.core, None, &[(vec![55; 16], empty)]).unwrap()).is_err()
    );
}

#[test]
fn containers_are_allocated_at_their_exact_length() {
    let (alice, _) = rich();
    let container = split_all(&alice).unwrap();
    assert!(
        container.capacity() == container.len(),
        "no grown-out copy of secrets"
    );
}
