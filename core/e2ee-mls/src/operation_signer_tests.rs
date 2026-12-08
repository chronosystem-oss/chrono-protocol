/*
 * chrono-protocol
 * operation_signer_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Corrupt dummy storage must fail before a signature becomes prepared output.
use super::*;

fn corrupt_signer(state: &Snapshot, field: &str) -> Snapshot {
    let mut next = state.clone();
    let (key, value) = state
        .kv
        .iter()
        .find_map(|(key, bytes)| {
            let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
            (value.get("private").is_some() && value.get("signature_scheme").is_some())
                .then(|| (key.clone(), value))
        })
        .expect("dummy signer record must exist");
    let mut value = value;
    if field == "private" || field == "public" {
        let first = value[field][0].as_u64().unwrap();
        value[field][0] = ((first + 1) % 256).into();
    } else {
        // Copy a valid serialized alternative scheme; no assumptions about its
        // serde enum spelling or numeric representation.
        let other = SignatureKeyPair::new(SignatureScheme::ECDSA_SECP256R1_SHA256).unwrap();
        value[field] = serde_json::to_value(other).unwrap()[field].clone();
    }
    next.kv
        .insert(key, serde_json::to_vec(&value).unwrap().into());
    next
}

#[test]
fn signer_record_must_match_selected_public_identity_and_scheme() {
    let state = Snapshot::bootstrap(b"public-dummy").unwrap();
    for field in ["public", "signature_scheme"] {
        let damaged = corrupt_signer(&state, field);
        let before = damaged.encode_secret().unwrap();
        assert!(matches!(
            evaluate(&damaged, Operation::KeyPackage),
            Err(Error::StateUnavailable)
        ));
        assert!(matches!(
            damaged.sign_validated(b"dummy"),
            Err(Error::StateUnavailable)
        ));
        assert!(damaged.encode_secret().unwrap() == before);
    }
}

#[test]
fn wrong_seed_is_rejected_before_prepared_signature_and_preserves_base() {
    let state = Snapshot::bootstrap(b"public-dummy").unwrap();
    let damaged = corrupt_signer(&state, "private");
    let before = damaged.encode_secret().unwrap();
    assert!(matches!(
        evaluate(&damaged, Operation::KeyPackage),
        Err(Error::CryptoRejected)
    ));
    assert!(matches!(
        damaged.sign_validated(b"dummy"),
        Err(Error::CryptoRejected)
    ));
    assert!(damaged.encode_secret().unwrap() == before);
    assert!(evaluate(&state, Operation::KeyPackage).is_ok());
    assert!(state.sign_validated(b"dummy").is_ok());
}
