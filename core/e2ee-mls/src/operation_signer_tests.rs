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
            let value = super::stored_value_view::try_json(bytes)?;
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

#[test]
fn bound_report_and_mls_signing_reject_a_changed_seed_after_warmup() {
    let (alice, _) = selected_group_tests::pair();
    let send = || Operation::SendBound {
        binding: selected_group_tests::route(55),
        body: b"dummy".to_vec(),
    };
    let warm = evaluate_in_group(&alice, &[55; 16], send())
        .unwrap()
        .prepared
        .next;
    let damaged = corrupt_signer(&warm, "private");
    let before = selected_group_tests::encoded(&damaged);
    assert!(matches!(
        evaluate_in_group(&damaged, &[55; 16], send()),
        Err(Error::CryptoRejected)
    ));
    assert!(selected_group_tests::encoded(&damaged) == before);
    assert!(evaluate_in_group(&warm, &[55; 16], send()).is_ok());
}
