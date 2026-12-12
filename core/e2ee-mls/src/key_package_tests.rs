/*
 * chrono-protocol
 * key_package_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/07.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Inspecting and discarding the private keys of unconsumed KeyPackages.
//! Fresh dummy states only; secrets are never printed.
use super::*;

fn identity(account: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [account; 16],
        device: [account + 20; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}

/// Publishes one KeyPackage and returns the new state, the wire and its reference.
fn publish(state: &Snapshot) -> (Snapshot, Vec<u8>, Vec<u8>) {
    let prepared = evaluate(state, Operation::KeyPackage).unwrap();
    let wire = prepared.wire.clone().unwrap();
    let (identity, public) = prepared.next.public_identity();
    let reference = verify_key_package(&wire, identity, public).unwrap();
    (prepared.next, wire, reference)
}

fn discard(state: &Snapshot, refs: Vec<Vec<u8>>) -> Result<Snapshot> {
    state.discard_key_packages(&KeyPackageDiscardRequest {
        key_package_refs: refs,
        expected_revision: state.revision,
    })
}

/// Alice opens a pairwise group with Bob's package; returns the Welcome and
/// Alice's signature key, which Bob pins when joining.
fn welcome_for(bob: &Snapshot, wire: &[u8], group: u8) -> (Vec<u8>, Vec<u8>) {
    let alice = Snapshot::bootstrap(&identity(1)).unwrap();
    let open = evaluate_pinned(
        &alice,
        Operation::Open {
            group_id: vec![group; 16],
            peer_identity: identity(2),
            key_package: wire.to_vec(),
        },
        bob.public_identity().1,
    )
    .unwrap();
    (open.welcome.unwrap(), alice.public_identity().1.to_vec())
}

/// Pinned join; the KeyPackage lookup decides whether Bob can process the Welcome.
fn join(bob: &Snapshot, (welcome, alice_key): (Vec<u8>, Vec<u8>), group: u8) -> Result<Prepared> {
    evaluate_pinned(
        bob,
        Operation::Join {
            group_id: vec![group; 16],
            peer_identity: identity(1),
            welcome,
        },
        &alice_key,
    )
}

#[test]
fn inspection_lists_every_unconsumed_package_with_its_reference_and_lifetime() {
    let mut bob = Snapshot::bootstrap(&identity(2)).unwrap();
    assert!(bob.inspect_key_packages().unwrap().1.is_empty());
    let mut expected = Vec::new();
    for _ in 0..3 {
        let (next, wire, reference) = publish(&bob);
        let (identity, public) = next.public_identity();
        let metadata = verify_key_package_metadata(&wire, identity, public).unwrap();
        expected.push(KeyPackageInspection {
            key_package_ref: reference,
            not_before: metadata.not_before,
            not_after: metadata.not_after,
        });
        bob = next;
    }
    expected.sort_by(|a, b| a.key_package_ref.cmp(&b.key_package_ref));
    let (revision, listed) = bob.inspect_key_packages().unwrap();
    assert!(revision == bob.revision && listed == expected);
    assert!(listed
        .iter()
        .all(|package| package.not_before < package.not_after));
    // The listing survives both codecs.
    for bytes in [
        bob.encode_secret().unwrap(),
        bob.encode_compact_secret().unwrap(),
    ] {
        assert!(
            Snapshot::decode_secret(&bytes)
                .unwrap()
                .inspect_key_packages()
                .unwrap()
                .1
                == expected
        );
    }
}

#[test]
fn discarding_removes_only_the_named_packages_and_their_welcomes_can_no_longer_join() {
    let bob = Snapshot::bootstrap(&identity(2)).unwrap();
    let (bob, wire_a, ref_a) = publish(&bob);
    let (bob, wire_b, ref_b) = publish(&bob);
    let before = bob.encode_secret().unwrap().len();
    let after = discard(&bob, vec![ref_a.clone()]).unwrap();
    assert!(after.revision == bob.revision + 1);
    let listed: Vec<_> = after
        .inspect_key_packages()
        .unwrap()
        .1
        .into_iter()
        .map(|p| p.key_package_ref)
        .collect();
    assert!(listed == vec![ref_b.clone()]);
    assert!(
        after.encode_secret().unwrap().len() < before,
        "the private keys left the state"
    );
    // The base is unchanged: it still holds both packages.
    assert!(bob.inspect_key_packages().unwrap().1.len() == 2);

    // A Welcome for the discarded package cannot be joined; one for the kept package can.
    assert!(join(&after, welcome_for(&bob, &wire_a, 70), 70).is_err());
    assert!(
        join(&bob, welcome_for(&bob, &wire_a, 71), 71).is_ok(),
        "the same Welcome joins before discarding"
    );
    let joined = join(&after, welcome_for(&bob, &wire_b, 72), 72).unwrap();
    // OpenMLS deletes a package once its Welcome is processed.
    assert!(joined.next.inspect_key_packages().unwrap().1.is_empty());
}

#[test]
fn invalid_discard_requests_change_nothing() {
    let bob = Snapshot::bootstrap(&identity(2)).unwrap();
    let (bob, _, ref_a) = publish(&bob);
    let (bob, _, ref_b) = publish(&bob);
    let mut unknown = ref_a.clone();
    unknown[0] ^= 1;
    let stale = KeyPackageDiscardRequest {
        key_package_refs: vec![ref_a.clone()],
        expected_revision: bob.revision - 1,
    };
    assert!(matches!(
        bob.discard_key_packages(&stale),
        Err(Error::RevisionConflict)
    ));
    assert!(matches!(
        discard(&bob, vec![ref_a.clone(), unknown]),
        Err(Error::StateUnavailable)
    ));
    for refs in [
        Vec::new(),
        vec![ref_a.clone(), ref_a.clone()],
        vec![ref_a[..31].to_vec()],
        vec![[ref_a.clone(), vec![0]].concat()],
        (0..=MAX_KEY_PACKAGE_DISCARD)
            .map(|i| vec![i as u8; 32])
            .collect(),
    ] {
        assert!(matches!(discard(&bob, refs), Err(Error::InvalidInput)));
    }
    // Nothing was deleted by any rejected request.
    assert!(bob.inspect_key_packages().unwrap().1.len() == 2);
    assert!(discard(&bob, vec![ref_b, ref_a])
        .unwrap()
        .inspect_key_packages()
        .unwrap()
        .1
        .is_empty());
}

#[test]
fn a_storage_key_of_an_unexpected_shape_fails_closed() {
    let bob = Snapshot::bootstrap(&identity(2)).unwrap();
    let (mut bob, _, _) = publish(&bob);
    let mut values = bob.kv.clone();
    let key = values
        .keys()
        .find(|key| key.starts_with(KEY_PACKAGE_STORAGE_LABEL))
        .unwrap()
        .clone();
    let value = values.get(&key).unwrap().clone();
    let mut odd = key.clone();
    odd.truncate(odd.len() - 2);
    values.insert(odd, value);
    bob.kv = values;
    assert!(matches!(
        bob.inspect_key_packages(),
        Err(Error::StateUnavailable)
    ));
}
