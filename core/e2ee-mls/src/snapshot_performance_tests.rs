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

#[test]
fn bound_decisions_match_exact_size_when_the_bound_exceeds_the_limit() {
    // Zero bytes serialize as "0," (2 per byte), so the 4n+1 bound is far above
    // the exact size. Around MAX_SNAPSHOT every fast check must still match the
    // exact decision, through validate_encoded_size and the compact codec.
    let base = Snapshot::bootstrap(b"public-dummy").unwrap();
    let fixed = base.fixed_encoded_size().unwrap();
    // One entry [[1],[v...]] inside [ ]: 2 + 3 + 3 + value.
    let room = MAX_SNAPSHOT - fixed - 8;
    let n = (room - 1) / 2;
    for (len, widen) in [(n - 1, 0), (n, 0), (n, 1), (n, 2), (n + 1, 0), (n + 1, 1)] {
        let mut value = vec![0u8; len];
        for byte in value.iter_mut().take(widen) {
            *byte = 10;
        }
        let mut state = base.clone();
        state.kv = SharedMap::try_from_iter(vec![(vec![1], value)]).unwrap();
        let exact = fixed + state.kv.json_array_len().unwrap();
        let fits = exact <= MAX_SNAPSHOT;
        assert!(fixed + state.kv.json_array_bound().unwrap() > MAX_SNAPSHOT);
        assert_eq!(
            state.validate_encoded_size().is_ok(),
            fits,
            "len {len} widen {widen}"
        );
        assert_eq!(state.encoded_size().is_ok(), fits);
        let compact = state.encode_compact_secret();
        assert_eq!(
            compact.is_ok(),
            fits,
            "compact encode len {len} widen {widen}"
        );
        if let Ok(bytes) = compact {
            assert!(compact_snapshot::decode_unvalidated(&bytes).is_ok());
        }
    }
}

#[test]
fn compact_decode_counts_exactly_across_many_values_near_the_limit() {
    // Several zero-filled values: the 4n+1 bound passes the limit part way
    // through decoding, so later pushes are checked against the exact size.
    let base = Snapshot::bootstrap(b"public-dummy").unwrap();
    let fixed = base.fixed_encoded_size().unwrap();
    let parts = 8usize;
    let per = (MAX_SNAPSHOT - fixed) / (2 * parts) - 64;
    let mut state = base.clone();
    state.kv =
        SharedMap::try_from_iter((0..parts as u8).map(|i| (vec![i], vec![0u8; per]))).unwrap();
    assert!(fixed + state.kv.json_array_bound().unwrap() > MAX_SNAPSHOT);
    let exact = fixed + state.kv.json_array_len().unwrap();
    assert!(exact <= MAX_SNAPSHOT);
    let bytes = state.encode_compact_secret().unwrap();
    assert!(compact_snapshot::decode_unvalidated(&bytes).is_ok());
    // One more sorted pair `,[[255],[0,...]]` adds 2n+10 bytes. The largest n
    // that fits is accepted; one byte more of value crosses the limit.
    let fits = (MAX_SNAPSHOT - exact - 10) / 2;
    let extra = fits + 1;
    let mut over = bytes.clone();
    let count = u32::from_be_bytes(over[16..20].try_into().unwrap()) + 1;
    over[16..20].copy_from_slice(&count.to_be_bytes());
    over.extend_from_slice(&1u32.to_be_bytes());
    over.extend_from_slice(&u32::try_from(extra).unwrap().to_be_bytes());
    over.push(255);
    over.extend(std::iter::repeat_n(0u8, extra));
    assert!(over.len() <= MAX_SNAPSHOT);
    assert!(compact_snapshot::decode_unvalidated(&over).is_err());
    // The same append that still fits is accepted.
    let mut under = bytes;
    under[16..20].copy_from_slice(&count.to_be_bytes());
    under.extend_from_slice(&1u32.to_be_bytes());
    under.extend_from_slice(&u32::try_from(fits).unwrap().to_be_bytes());
    under.push(255);
    under.extend(std::iter::repeat_n(0u8, fits));
    assert!(compact_snapshot::decode_unvalidated(&under).is_ok());
}
