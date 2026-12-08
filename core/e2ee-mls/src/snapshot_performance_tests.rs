/*
 * chrono-protocol
 * snapshot_performance_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Preserve serialized state and failure isolation while removing wasted copies.
use super::*;

#[test]
fn immutable_clone_shares_storage_but_provider_never_mutates_base() {
    let base = Snapshot::bootstrap(b"public-dummy").unwrap();
    let copy = base.clone();
    let (key, value) = base.kv.iter().next().unwrap();
    assert!(value.ptr_eq(copy.kv.get(key).unwrap()));
    let original = base.encode_secret().unwrap();
    let prepared = evaluate(&copy, Operation::KeyPackage).unwrap();
    assert!(value.ptr_eq(prepared.next.kv.get(key).unwrap()));
    assert!(base.encode_secret().unwrap() == original);
    assert!(copy.encode_secret().unwrap() == original);
    assert!(Snapshot::decode_secret(&prepared.next.encode_secret().unwrap()).is_ok());
}

#[test]
fn legacy_vec_json_layout_is_byte_identical() {
    let base = Snapshot::bootstrap(b"public-dummy").unwrap();
    let json = base.encode_secret().unwrap();
    let value: serde_json::Value = serde_json::from_slice(&json).unwrap();
    let legacy: Vec<(Vec<u8>, Vec<u8>)> = serde_json::from_value(value["kv"].clone()).unwrap();
    assert!(serde_json::to_vec(&legacy).unwrap() == serde_json::to_vec(&base.kv).unwrap());
    assert!(
        Snapshot::decode_secret(&json)
            .unwrap()
            .encode_secret()
            .unwrap()
            == json
    );
}

#[test]
fn exact_bound_matches_actual_serde_size_at_digit_and_container_boundaries() {
    let base = Snapshot::bootstrap(b"public-dummy").unwrap();
    for count in [0, 1, 2, 9, 100] {
        for length in [0, 1, 9, 10, 99, 100, 255, 1024] {
            let mut candidate = base.clone();
            candidate.kv = SharedMap::try_from_iter((0..count).map(|index| {
                let key = if index == 0 {
                    vec![]
                } else {
                    vec![index as u8; index % 4 + 1]
                };
                let value: Vec<u8> = (0..length).map(|n| (n % 256) as u8).collect();
                (key, value)
            }))
            .unwrap();
            // Derive the exact artificial boundary from the same helper algorithm
            // via metadata + independent full serialization, not an approximate cap.
            let serialized = serde_json::to_vec(&candidate).unwrap();
            assert!(candidate.validate_encoded_size().is_ok());
            assert!(serialized.len() <= MAX_SNAPSHOT);
            assert_eq!(candidate.encoded_size().unwrap(), serialized.len());
        }
    }
}

#[test]
fn oversize_is_rejected_without_materializing_a_second_full_json_buffer() {
    let mut state = Snapshot::bootstrap(b"public-dummy").unwrap();
    state.kv = SharedMap::try_from_iter(vec![(vec![1], vec![255; MAX_SNAPSHOT / 4 + 1])]).unwrap();
    assert!(state.validate_encoded_size().is_err());
}

#[test]
fn public_pin_cache_is_immutable_and_never_loaded_from_secret_json() {
    let mut state = Snapshot::bootstrap(b"public-dummy").unwrap();
    state.known_groups = Arc::new(
        (0..100)
            .map(|n| GroupPin {
                group_id: vec![n; 16],
                peer_identity: vec![n; 49],
                peer_signature: vec![n; 32],
            })
            .collect(),
    );
    state.refresh_known_groups_json_len().unwrap();
    let clone = state.clone();
    assert!(Arc::ptr_eq(&state.known_groups, &clone.known_groups));
    let bytes = serde_json::to_vec(&state).unwrap();
    assert_eq!(state.encoded_size().unwrap(), bytes.len());
    let reparsed: Snapshot = serde_json::from_slice(&bytes).unwrap();
    assert!(reparsed.known_groups_json_len.is_none());
    assert_eq!(reparsed.encoded_size().unwrap(), bytes.len());
    let mut value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    value["known_groups_json_len"] = 0.into();
    assert!(serde_json::from_value::<Snapshot>(value).is_err());
}
