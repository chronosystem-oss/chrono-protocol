/*
 * chrono-protocol
 * group_retirement.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Application retirement authority is tested by native storage tests separately.
//! No snapshot, key or message content is formatted on assertion failure.
use chrono_protocol_mls::{
    binding::{CredentialBinding, RoutingBinding},
    evaluate, evaluate_pinned, GroupRetirementRequest, Operation, Snapshot,
    UnopenedGroupDiscardRequest,
};

fn credential(account: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [account; 16],
        device: [account + 20; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}
fn open(alice: &Snapshot, bob: &Snapshot, group_id: Vec<u8>) -> (Snapshot, Snapshot) {
    let package = evaluate(bob, Operation::KeyPackage).unwrap();
    let created = evaluate_pinned(
        alice,
        Operation::Open {
            group_id: group_id.clone(),
            peer_identity: credential(2),
            key_package: package.wire.unwrap(),
        },
        bob.public_identity().1,
    )
    .unwrap();
    let joined = evaluate_pinned(
        &package.next,
        Operation::Join {
            group_id,
            peer_identity: credential(1),
            welcome: created.welcome.unwrap(),
        },
        alice.public_identity().1,
    )
    .unwrap();
    // Model the explicit server acceptance boundary; retirement correctly
    // rejects an unmerged local Open/Commit.
    let accepted = evaluate(&created.next, Operation::MergeAcceptedCommit)
        .unwrap()
        .next;
    (accepted, joined.next)
}

fn deliver(alice: &Snapshot, bob: &Snapshot, group_id: Vec<u8>, generation: u64, body: &[u8]) {
    let binding = RoutingBinding {
        version: 1,
        environment: 1,
        thread_id: vec![90; 16],
        group_id,
        group_generation: generation,
        mls_epoch: 1,
        sender_credential: credential(1),
        recipient_credential: credential(2),
        logical_id: vec![91; 16],
        attempt_id: vec![92; 16],
        blob_ids: vec![],
        delivery_class: 0,
    };
    let sent = evaluate(
        alice,
        Operation::SendBound {
            binding: binding.clone(),
            body: body.to_vec(),
        },
    )
    .unwrap();
    let received = evaluate(
        bob,
        Operation::ReceiveBound {
            binding,
            wire: sent.wire.unwrap(),
        },
    )
    .unwrap();
    assert!(received.plaintext.unwrap() == body);
}

#[test]
fn sdk_deletes_only_retired_group_and_preserves_other_group_and_identity() {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let (alice, bob) = open(&alice, &bob, vec![4; 16]);
    let (alice, bob) = open(&alice, &bob, vec![5; 16]);
    let original = alice.encode_secret().unwrap();
    let request = GroupRetirementRequest {
        group_id: vec![4; 16],
        replacement_group_id: vec![5; 16],
        expected_epoch: 1,
    };
    let retired = alice.retire_group(&request).unwrap();
    assert!(retired.encode_secret().unwrap().len() < original.len());
    assert!(alice.encode_secret().unwrap() == original);
    assert!(retired.public_identity() == alice.public_identity());
    assert!(evaluate(&retired, Operation::SelectGroup(vec![4; 16])).is_err());
    assert!(retired.retire_group(&request).is_err());
    let restored = Snapshot::decode_secret(&retired.encode_secret().unwrap()).unwrap();
    deliver(&restored, &bob, vec![5; 16], 2, b"retained-group");
    assert!(evaluate(&restored, Operation::KeyPackage).is_ok());
}

#[test]
fn wrong_epoch_missing_replacement_and_pending_commit_cannot_delete() {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let (alice, bob) = open(&alice, &bob, vec![4; 16]);
    let (alice, _) = open(&alice, &bob, vec![5; 16]);
    for request in [
        GroupRetirementRequest {
            group_id: vec![4; 16],
            replacement_group_id: vec![5; 16],
            expected_epoch: 2,
        },
        GroupRetirementRequest {
            group_id: vec![4; 16],
            replacement_group_id: vec![4; 16],
            expected_epoch: 1,
        },
        GroupRetirementRequest {
            group_id: vec![4; 16],
            replacement_group_id: vec![9; 16],
            expected_epoch: 1,
        },
    ] {
        assert!(alice.retire_group(&request).is_err());
    }
    let selected = evaluate(&alice, Operation::SelectGroup(vec![4; 16]))
        .unwrap()
        .next;
    let pending = evaluate(&selected, Operation::Update).unwrap().next;
    let request = GroupRetirementRequest {
        group_id: vec![4; 16],
        replacement_group_id: vec![5; 16],
        expected_epoch: 1,
    };
    assert!(pending.retire_group(&request).is_err());
    assert!(evaluate(&pending, Operation::ClearClosedCommit)
        .unwrap()
        .next
        .retire_group(&request)
        .is_ok());
}

#[test]
fn repeated_rotation_can_reclaim_the_256_group_budget() {
    let mut alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let mut bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let mut previous = 1u128.to_be_bytes().to_vec();
    (alice, bob) = open(&alice, &bob, previous.clone());
    for generation in 2..=261u128 {
        let next_id = generation.to_be_bytes().to_vec();
        (alice, bob) = open(&alice, &bob, next_id.clone());
        let request = GroupRetirementRequest {
            group_id: previous,
            replacement_group_id: next_id.clone(),
            expected_epoch: 1,
        };
        alice = alice.retire_group(&request).unwrap();
        bob = bob.retire_group(&request).unwrap();
        alice = Snapshot::decode_secret(&alice.encode_secret().unwrap()).unwrap();
        bob = Snapshot::decode_secret(&bob.encode_secret().unwrap()).unwrap();
        previous = next_id;
    }
    assert_eq!(alice.epoch().unwrap(), 1);
    deliver(&alice, &bob, previous, 261, b"after-260-rotations");
}

#[test]
fn inventory_is_complete_read_only_and_reports_unmerged_commit() {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let before = alice.encode_secret().unwrap();
    assert!(alice.inspect_groups().unwrap().1.is_empty());
    assert!(alice.encode_secret().unwrap() == before);
    let (alice, bob) = open(&alice, &bob, vec![7; 16]);
    let (alice, bob) = open(&alice, &bob, vec![3; 16]);
    let before = alice.encode_secret().unwrap();
    let (revision, groups) = alice.inspect_groups().unwrap();
    assert_eq!(groups.len(), 2);
    assert!(groups[0].group_id == vec![3; 16] && groups[1].group_id == vec![7; 16]);
    assert!(groups
        .iter()
        .all(|group| group.epoch == 1 && !group.pending_commit));
    assert!(alice.encode_secret().unwrap() == before);
    assert_eq!(alice.inspect_groups().unwrap().0, revision);
    let package = evaluate(&bob, Operation::KeyPackage).unwrap();
    let pending = evaluate_pinned(
        &alice,
        Operation::Open {
            group_id: vec![9; 16],
            peer_identity: credential(2),
            key_package: package.wire.unwrap(),
        },
        bob.public_identity().1,
    )
    .unwrap()
    .next;
    let (_, groups) = pending.inspect_groups().unwrap();
    assert_eq!(groups.len(), 3);
    assert_eq!(
        groups.iter().filter(|group| group.pending_commit).count(),
        1
    );
}

#[test]
fn hundred_active_threads_survive_more_than_256_lifetime_groups() {
    let mut alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let mut bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let mut active = Vec::new();
    for identifier in 1..=100u128 {
        let group = identifier.to_be_bytes().to_vec();
        (alice, bob) = open(&alice, &bob, group.clone());
        active.push(group);
    }
    for rotation in 0..260usize {
        let slot = rotation % active.len();
        let group = (101 + rotation as u128).to_be_bytes().to_vec();
        (alice, bob) = open(&alice, &bob, group.clone());
        let request = GroupRetirementRequest {
            group_id: active[slot].clone(),
            replacement_group_id: group.clone(),
            expected_epoch: 1,
        };
        alice = alice.retire_group(&request).unwrap();
        bob = bob.retire_group(&request).unwrap();
        active[slot] = group;
        if rotation % 25 == 0 {
            assert_eq!(alice.inspect_groups().unwrap().1.len(), 100);
            assert_eq!(bob.inspect_groups().unwrap().1.len(), 100);
            alice = Snapshot::decode_secret(&alice.encode_secret().unwrap()).unwrap();
            bob = Snapshot::decode_secret(&bob.encode_secret().unwrap()).unwrap();
        }
    }
    assert_eq!(alice.inspect_groups().unwrap().1.len(), 100);
    for slot in [0usize, 50, 99] {
        let a = evaluate(&alice, Operation::SelectGroup(active[slot].clone()))
            .unwrap()
            .next;
        let b = evaluate(&bob, Operation::SelectGroup(active[slot].clone()))
            .unwrap()
            .next;
        deliver(
            &a,
            &b,
            active[slot].clone(),
            4,
            b"public-after-260-rotations-100-active",
        );
    }
}

fn pending_open(alice: &Snapshot, bob: &Snapshot, id: Vec<u8>) -> Snapshot {
    let package = evaluate(bob, Operation::KeyPackage).unwrap();
    evaluate_pinned(
        alice,
        Operation::Open {
            group_id: id,
            peer_identity: credential(2),
            key_package: package.wire.unwrap(),
        },
        bob.public_identity().1,
    )
    .unwrap()
    .next
}

#[test]
fn closed_unopened_last_group_can_be_removed_and_identity_can_open_again() {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let pending = pending_open(&alice, &bob, vec![12; 16]);
    let before = pending.encode_secret().unwrap();
    let next = pending
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![12; 16],
            expected_revision: pending.revision,
        })
        .unwrap();
    assert!(pending.encode_secret().unwrap() == before);
    assert!(next.inspect_groups().unwrap().1.is_empty());
    assert!(next.public_identity() == alice.public_identity());
    let restored = Snapshot::decode_secret(&next.encode_secret().unwrap()).unwrap();
    assert!(restored.epoch().is_err());
    assert!(evaluate(&restored, Operation::KeyPackage).is_ok());
    let (reopened, peer) = open(&restored, &bob, vec![13; 16]);
    deliver(&reopened, &peer, vec![13; 16], 1, b"after-closed-open");
}

#[test]
fn closed_unopened_removal_preserves_accepted_other_group_and_rejects_stale_revision() {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let (alice, bob) = open(&alice, &bob, vec![11; 16]);
    let pending = pending_open(&alice, &bob, vec![12; 16]);
    assert!(pending
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![12; 16],
            expected_revision: pending.revision - 1,
        })
        .is_err());
    let next = pending
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![12; 16],
            expected_revision: pending.revision,
        })
        .unwrap();
    assert_eq!(next.inspect_groups().unwrap().1.len(), 1);
    deliver(&next, &bob, vec![11; 16], 1, b"other-group-kept");
    assert!(next
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![11; 16],
            expected_revision: next.revision,
        })
        .is_err());
    let updated = evaluate(&next, Operation::Update).unwrap().next;
    assert!(updated
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![11; 16],
            expected_revision: updated.revision,
        })
        .is_err());
}

#[test]
fn malformed_or_already_discarded_unopened_request_cannot_delete() {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let pending = pending_open(&alice, &bob, vec![12; 16]);
    for id in [vec![0; 16], vec![12; 15], vec![14; 16]] {
        assert!(pending
            .discard_unopened_group(&UnopenedGroupDiscardRequest {
                group_id: id,
                expected_revision: pending.revision,
            })
            .is_err());
    }
    let next = pending
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![12; 16],
            expected_revision: pending.revision,
        })
        .unwrap();
    assert!(next
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![12; 16],
            expected_revision: next.revision,
        })
        .is_err());
}

#[test]
fn three_hundred_closed_opens_do_not_exhaust_group_budget() {
    let mut alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    for identifier in 1..=300u128 {
        let group = identifier.to_be_bytes().to_vec();
        let pending = pending_open(&alice, &bob, group.clone());
        alice = pending
            .discard_unopened_group(&UnopenedGroupDiscardRequest {
                group_id: group,
                expected_revision: pending.revision,
            })
            .unwrap();
        alice = Snapshot::decode_secret(&alice.encode_secret().unwrap()).unwrap();
        assert!(alice.inspect_groups().unwrap().1.is_empty());
    }
    let (alice, bob) = open(&alice, &bob, vec![50; 16]);
    deliver(&alice, &bob, vec![50; 16], 1, b"after-300-closed-opens");
}
