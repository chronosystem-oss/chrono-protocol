/*
 * chrono-protocol
 * compact_snapshot_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Dynamic in-memory dummy states only. Never print/save encoded secret bytes.
use super::*;
use zeroize::Zeroizing;
fn identity(v: u8) -> Vec<u8> {
    binding::CredentialBinding {
        environment: 1,
        account: [v; 16],
        device: [v + 20; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}
fn route() -> binding::RoutingBinding {
    binding::RoutingBinding {
        version: 1,
        environment: 1,
        thread_id: vec![90; 16],
        group_id: vec![55; 16],
        group_generation: 1,
        mls_epoch: 1,
        sender_credential: identity(1),
        recipient_credential: identity(2),
        logical_id: vec![91; 16],
        attempt_id: vec![92; 16],
        blob_ids: vec![],
        delivery_class: 0,
    }
}
fn fresh(v: u8) -> Snapshot {
    Snapshot::bootstrap(&identity(v)).unwrap()
}
fn compact(state: &Snapshot) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(state.encode_compact_secret().unwrap())
}
fn legacy(state: &Snapshot) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(state.encode_secret().unwrap())
}
fn roundtrip(state: &Snapshot) -> Snapshot {
    Snapshot::decode_secret(&compact(state)).unwrap()
}
fn reject(bytes: &[u8]) {
    assert!(
        Snapshot::decode_secret(bytes).is_err(),
        "malformed local snapshot accepted"
    );
}
fn metadata(state: &Snapshot) -> Zeroizing<Vec<u8>> {
    let mut state = state.clone();
    state.kv = openmls_memory_storage::SharedMap::default();
    Zeroizing::new(serde_json::to_vec(&state).unwrap())
}
fn frame(meta: &[u8], entries: &[(&[u8], &[u8])]) -> Zeroizing<Vec<u8>> {
    let mut out = Zeroizing::new(Vec::new());
    out.extend_from_slice(compact_snapshot::MAGIC);
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&(meta.len() as u32).to_be_bytes());
    out.extend_from_slice(&(entries.len() as u32).to_be_bytes());
    out.extend_from_slice(meta);
    for (key, value) in entries {
        out.extend_from_slice(&(key.len() as u32).to_be_bytes());
        out.extend_from_slice(&(value.len() as u32).to_be_bytes());
        out.extend_from_slice(key);
        out.extend_from_slice(value);
    }
    out
}
#[test]
fn compact_roundtrip_preserves_legacy_writer_and_original_state() {
    let state = fresh(1);
    let before = legacy(&state);
    assert!(before.first() == Some(&b'{'));
    let encoded = compact(&state);
    assert!(encoded.starts_with(compact_snapshot::MAGIC));
    assert!(
        encoded.len() < before.len(),
        "bootstrap packing did not reduce bytes"
    );
    let decoded = Snapshot::decode_secret(&encoded).unwrap();
    assert!(
        legacy(&decoded).as_slice() == before.as_slice(),
        "canonical state changed"
    );
    assert!(
        legacy(&state).as_slice() == before.as_slice(),
        "base changed"
    );
    let legacy_decoded = Snapshot::decode_secret(&before).unwrap();
    assert!(
        legacy(&legacy_decoded).as_slice() == before.as_slice(),
        "legacy decoding changed"
    );
}
#[test]
fn compact_rejects_bad_framing_lengths_order_duplicates_and_trailing() {
    let state = fresh(1);
    let good = compact(&state);
    for size in [0, 1, 7, 8, 9, 11, 12, 15, 16, 19, good.len() - 1] {
        reject(&good[..size]);
    }
    for (index, value) in [(0, b'X'), (8, 1), (9, 2), (10, 1), (11, 1)] {
        let mut bad = Zeroizing::new(good.to_vec());
        bad[index] = value;
        reject(&bad);
    }
    for start in [12, 16] {
        let mut bad = Zeroizing::new(good.to_vec());
        bad[start..start + 4].copy_from_slice(&u32::MAX.to_be_bytes());
        reject(&bad);
    }
    let meta_len = u32::from_be_bytes(good[12..16].try_into().unwrap()) as usize;
    let record = compact_snapshot::HEADER + meta_len;
    for start in [record, record + 4] {
        let mut bad = Zeroizing::new(good.to_vec());
        bad[start..start + 4].copy_from_slice(&u32::MAX.to_be_bytes());
        reject(&bad);
    }
    let mut trailing = Zeroizing::new(good.to_vec());
    trailing.push(0);
    reject(&trailing);
    let meta = metadata(&state);
    reject(&frame(&meta, &[(b"same", b"[]"), (b"same", b"[]")]));
    reject(&frame(&meta, &[(b"z", b"[]"), (b"a", b"[]")]));
    let mut zero_count = Zeroizing::new(good.to_vec());
    zero_count[16..20].copy_from_slice(&0u32.to_be_bytes());
    reject(&zero_count);
}
#[test]
fn compact_rejects_metadata_kv_mixing_unknown_fields_and_bad_json() {
    let state = fresh(1);
    let raw = legacy(&state);
    reject(&frame(&raw, &[]));
    let meta = metadata(&state);
    let mut parsed: serde_json::Value = serde_json::from_slice(&meta).unwrap();
    parsed["unknown_codec_field"] = true.into();
    let unknown = Zeroizing::new(serde_json::to_vec(&parsed).unwrap());
    reject(&frame(&unknown, &[]));
    reject(&frame(b"not-json", &[]));
    reject(&frame(&[0xff], &[]));
}
#[test]
fn compact_one_time_package_provisional_rollback_and_native_messages() {
    let alice = fresh(1);
    let bob = fresh(2);
    let package = evaluate(&bob, Operation::KeyPackage).unwrap();
    let bob_package = roundtrip(&package.next);
    assert!(
        bob_package
            .kv
            .keys()
            .any(|key| key.starts_with(b"KeyPackage")),
        "one-time package missing before Join"
    );
    let bob_before = legacy(&bob_package);
    let opened = evaluate_pinned(
        &alice,
        Operation::Open {
            group_id: vec![55; 16],
            peer_identity: identity(2),
            key_package: package.wire.unwrap(),
        },
        bob_package.public_identity().1,
    )
    .unwrap();
    let welcome = opened.welcome.unwrap();
    let joined = evaluate_pinned(
        &bob_package,
        Operation::Join {
            group_id: vec![55; 16],
            peer_identity: identity(1),
            welcome: welcome.clone(),
        },
        alice.public_identity().1,
    )
    .unwrap();
    assert!(
        joined.expected_revision == bob_package.revision,
        "CAS base revision changed"
    );
    assert!(
        legacy(&bob_package).as_slice() == bob_before.as_slice(),
        "provisional Join mutated base"
    );
    let bob_joined = roundtrip(&joined.next);
    assert!(
        !bob_joined
            .kv
            .keys()
            .any(|key| key.starts_with(b"KeyPackage")),
        "committed next retained consumed package"
    );
    assert!(
        evaluate_pinned(
            &bob_joined,
            Operation::Join {
                group_id: vec![55; 16],
                peer_identity: identity(1),
                welcome
            },
            alice.public_identity().1
        )
        .is_err(),
        "Join replay accepted"
    );
    let alice_joined = roundtrip(
        &evaluate(&opened.next, Operation::MergeAcceptedCommit)
            .unwrap()
            .next,
    );
    let body = b"public codec dummy".to_vec();
    let sent = evaluate(
        &alice_joined,
        Operation::SendBound {
            binding: route(),
            body: body.clone(),
        },
    )
    .unwrap();
    let wire = sent.wire.unwrap();
    let bob_before_receive = legacy(&bob_joined);
    let mut damaged = wire.clone();
    let end = damaged.len() - 1;
    damaged[end] ^= 1;
    assert!(
        evaluate(
            &bob_joined,
            Operation::ReceiveBound {
                binding: route(),
                wire: damaged
            }
        )
        .is_err(),
        "tamper accepted"
    );
    assert!(
        legacy(&bob_joined).as_slice() == bob_before_receive.as_slice(),
        "failed receive mutated base"
    );
    let received = evaluate(
        &bob_joined,
        Operation::ReceiveBound {
            binding: route(),
            wire: wire.clone(),
        },
    )
    .unwrap();
    assert!(
        received.plaintext.as_deref() == Some(body.as_slice()),
        "message mismatch"
    );
    let after = roundtrip(&received.next);
    assert!(
        evaluate(
            &after,
            Operation::ReceiveBound {
                binding: route(),
                wire
            }
        )
        .is_err(),
        "message replay accepted"
    );
}
#[test]
fn compact_preserves_physical_and_exact_legacy_logical_32mib_bounds() {
    let mut physical = Zeroizing::new(vec![0; MAX_SNAPSHOT + 1]);
    physical[..8].copy_from_slice(compact_snapshot::MAGIC);
    reject(&physical);
    drop(physical);
    let mut state = fresh(1);
    let key = vec![1];
    state.kv.insert(key.clone(), Vec::new().into());
    let overhead = state.encoded_size().unwrap();
    let budget = MAX_SNAPSHOT - overhead;
    let length = (budget + 1).div_ceil(4);
    let mut value = vec![255; length];
    let over = (4 * length - 1) - budget;
    match over {
        0 => {}
        1 => value[0] = 99,
        2 => value[0] = 0,
        3 => {
            value[0] = 0;
            value[1] = 99;
        }
        _ => panic!("public size arithmetic failure"),
    }
    state.kv.insert(key.clone(), value.into());
    assert!(
        state.encoded_size().unwrap() == MAX_SNAPSHOT,
        "logical boundary calculation mismatch"
    );
    let encoded = compact(&state);
    assert!(encoded.len() < MAX_SNAPSHOT);
    let decoded = Snapshot::decode_secret(&encoded).unwrap();
    assert!(
        decoded.encoded_size().unwrap() == MAX_SNAPSHOT,
        "logical size changed"
    );
    drop(decoded);
    drop(encoded);
    let mut too_large = state.kv.get(&key).unwrap().to_vec();
    too_large.push(255);
    state.kv.insert(key, too_large.into());
    assert!(
        state.encode_compact_secret().is_err(),
        "logical over-budget encode accepted"
    );
    let meta = metadata(&state);
    let entries: Vec<_> = state
        .kv
        .iter()
        .map(|(key, value)| (key.as_slice(), value.as_ref()))
        .collect();
    let packed = frame(&meta, &entries);
    assert!(
        packed.len() < MAX_SNAPSHOT,
        "fixture must distinguish physical/logical limits"
    );
    reject(&packed);
}

/// The JSON secret encoding is written once into an exact-size allocation, with
/// the same bytes as a plain serde_json encoding, and still decodes.
#[test]
fn json_secret_encoding_uses_one_exact_allocation() {
    let (alice, _) = crate::selected_group_tests::pair();
    let bytes = Zeroizing::new(alice.encode_secret().unwrap());
    assert!(bytes.capacity() == bytes.len());
    assert!(*bytes == *Zeroizing::new(serde_json::to_vec(&alice).unwrap()));
    let decoded = Snapshot::decode_secret(&bytes).unwrap();
    assert!(*Zeroizing::new(decoded.encode_secret().unwrap()) == *bytes);
}
