// Created by Kimiharu Miyakoshi on 2026/10/25.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
//! Throwaway dummy keys only; never format secret material or signatures.
use super::*;
use tls_codec::{DeserializeBytes as _, Serialize as _};
use zeroize::Zeroizing;

fn dummy() -> SignatureKeyPair {
    let seed = Zeroizing::new([27; 32]);
    let signer = ed25519_dalek::SigningKey::from_bytes(&seed);
    SignatureKeyPair::from_raw(
        SignatureScheme::ED25519,
        seed.to_vec(),
        signer.verifying_key().to_bytes().to_vec(),
    )
}

#[test]
fn operation_signer_matches_existing_bytes_for_distinct_payloads_and_derives_once() {
    let source = dummy();
    let operation = source.operation_signer();
    for payload in [b"public one".as_slice(), b"public two", b"", &[0x61; 256]] {
        let original = source.sign(payload).unwrap();
        let actual = operation.sign(payload).unwrap();
        assert!(original == actual);
        let key = ed25519_dalek::VerifyingKey::try_from(source.public()).unwrap();
        let signature = ed25519_dalek::Signature::from_slice(&actual).unwrap();
        assert!(key.verify_strict(payload, &signature).is_ok());
    }
    assert!(operation.derivation_attempts.get() == 1);
}

#[test]
fn no_signature_means_no_derivation_and_separate_operations_do_not_share_state() {
    let source = dummy();
    let first = source.operation_signer();
    let second = source.operation_signer();
    assert!(first.parsed.get().is_none() && first.derivation_attempts.get() == 0);
    assert!(second.parsed.get().is_none() && second.derivation_attempts.get() == 0);
    first.sign(b"public one").unwrap();
    assert!(first.derivation_attempts.get() == 1 && second.derivation_attempts.get() == 0);
    second.sign(b"public two").unwrap();
    assert!(second.derivation_attempts.get() == 1);
    let first_key = first.ed25519_key().unwrap();
    let second_key = second.ed25519_key().unwrap();
    assert!(!std::ptr::eq(first_key, second_key));
    drop(first);
    drop(second);
    let next = source.operation_signer();
    assert!(next.derivation_attempts.get() == 0);
}

#[test]
fn invalid_private_lengths_reject_before_signing_and_failure_stays_rejected() {
    let valid = dummy();
    for length in [0, 31, 33, 64] {
        let source = SignatureKeyPair::from_raw(
            SignatureScheme::ED25519,
            vec![1; length],
            valid.public().to_vec(),
        );
        assert!(source.sign(b"public").is_err());
        let operation = source.operation_signer();
        assert!(operation.sign(b"public").is_err());
        assert!(operation.sign(b"changed").is_err());
        assert!(operation.derivation_attempts.get() == 1);
    }
}

#[test]
fn inconsistent_or_invalid_stored_public_is_rejected_before_signature_output() {
    let valid = dummy();
    let mut wrong = valid.public().to_vec();
    wrong[0] ^= 1;
    for public in [wrong, vec![], vec![0; 31], vec![0; 32], vec![0; 33]] {
        let source = SignatureKeyPair::from_raw(
            SignatureScheme::ED25519,
            valid.private.as_slice().to_vec(),
            public,
        );
        // Preserve old API behavior while the new wrapper strengthens pair
        // consistency. No malformed signature is returned by this wrapper.
        assert!(source.sign(b"public").is_ok());
        let operation = source.operation_signer();
        assert!(operation.sign(b"public").is_err());
        assert!(operation.sign(b"other").is_err());
        assert!(operation.derivation_attempts.get() == 1);
    }
}

#[test]
fn operation_lifetime_does_not_change_source_serde_or_tls_wire() {
    let source = dummy();
    let json_before = Zeroizing::new(serde_json::to_vec(&source).unwrap());
    let tls_before = Zeroizing::new(source.tls_serialize_detached().unwrap());
    {
        let operation = source.operation_signer();
        operation.sign(b"one").unwrap();
        operation.sign(b"two").unwrap();
    }
    let json_after = Zeroizing::new(serde_json::to_vec(&source).unwrap());
    let tls_after = Zeroizing::new(source.tls_serialize_detached().unwrap());
    assert!(*json_before == *json_after && *tls_before == *tls_after);
    let decoded: SignatureKeyPair = serde_json::from_slice(&json_after).unwrap();
    assert!(decoded.operation_signer().sign(b"public").unwrap() == source.sign(b"public").unwrap());
    let (decoded, remaining) = SignatureKeyPair::tls_deserialize_bytes(&tls_after).unwrap();
    assert!(remaining.is_empty());
    assert!(decoded.operation_signer().sign(b"public").unwrap() == source.sign(b"public").unwrap());
}

#[test]
fn parsed_key_has_zeroize_on_drop_and_other_schemes_keep_existing_behavior() {
    fn require_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}
    require_zeroize_on_drop::<ed25519_dalek::SigningKey>();
    let source = SignatureKeyPair::new(SignatureScheme::ECDSA_SECP256R1_SHA256).unwrap();
    let operation = source.operation_signer();
    assert!(operation.signature_scheme() == source.signature_scheme());
    assert!(operation.sign(b"public").unwrap() == source.sign(b"public").unwrap());
    assert!(operation.derivation_attempts.get() == 0 && operation.parsed.get().is_none());
}

/// Every timed operation constructs a fresh wrapper, includes its first derive
/// and public consistency check, and drops the key before stopping the timer.
#[test]
#[ignore = "Explicit release diagnostic; coordinate idle CPU with Root first"]
fn compare_operation_local_signer_with_existing_sign_per_operation() {
    use std::hint::black_box;
    use std::time::Instant;
    let source = dummy();
    for count in [1, 2, 3, 5] {
        let payloads: Vec<_> = (0..count)
            .map(|index| {
                let mut value = format!("public dummy payload {index}:").into_bytes();
                value.resize(256, 0x61);
                value
            })
            .collect();
        let expected: Vec<_> = payloads
            .iter()
            .map(|body| source.sign(body).unwrap())
            .collect();
        {
            let operation = source.operation_signer();
            for (body, expected) in payloads.iter().zip(&expected) {
                assert!(operation.sign(body).unwrap() == *expected);
            }
            assert!(operation.derivation_attempts.get() == 1);
        }
        for repetition in 0..4 {
            let order = if repetition % 2 == 0 {
                [false, true]
            } else {
                [true, false]
            };
            for local in order {
                let mut times = Vec::with_capacity(1000);
                for index in 0..1100 {
                    let start = Instant::now();
                    if local {
                        let operation = black_box(&source).operation_signer();
                        for body in &payloads {
                            black_box(operation.sign(black_box(body)).unwrap());
                        }
                        drop(operation);
                    } else {
                        for body in &payloads {
                            black_box(black_box(&source).sign(black_box(body)).unwrap());
                        }
                    }
                    let elapsed = start.elapsed().as_nanos();
                    if index >= 100 {
                        times.push(elapsed);
                    }
                }
                times.sort_unstable();
                println!("operation_signer_timing signatures={count} local={local} repetition={repetition} measured=1000 warmup=100 payload_bytes=256 p50_ns={} p95_ns={}",times[500],times[950]);
            }
        }
    }
}

#[test]
fn prepared_key_moves_without_derivation_and_still_signs_each_distinct_payload() {
    fn require_drop<T: zeroize::ZeroizeOnDrop>() {}
    require_drop::<PreparedOperationSignerKey>();
    let source = dummy();
    let first = source.operation_signer();
    first.sign(b"first public dummy").unwrap();
    assert!(first.derivation_attempts.get() == 1);
    let key = first.into_prepared_key().unwrap();
    assert!(key.matches_source(&source));
    let reused = OperationSigner::with_prepared(&source, key).unwrap();
    for body in [b"second".as_slice(), b"third", b""] {
        assert!(reused.sign(body).unwrap() == source.sign(body).unwrap());
    }
    assert!(reused.derivation_attempts.get() == 0);
    assert!(reused.into_prepared_key().is_some());
}

#[test]
fn prepared_key_cannot_sign_changed_seed_public_scheme_or_length() {
    let source = dummy();
    for kind in 0..4 {
        let first = source.operation_signer();
        first.sign(b"public").unwrap();
        let prepared = first.into_prepared_key().unwrap();
        let mut private = source.private.as_slice().to_vec();
        let mut public = source.public.clone();
        let mut scheme = source.signature_scheme;
        match kind {
            0 => private[0] ^= 1,
            1 => public[0] ^= 1,
            2 => scheme = SignatureScheme::ECDSA_SECP256R1_SHA256,
            _ => {
                private.pop();
            }
        }
        let changed = SignatureKeyPair::from_raw(scheme, private, public);
        assert!(!prepared.matches_source(&changed));
        assert!(OperationSigner::with_prepared(&changed, prepared).is_err());
    }
}

#[test]
fn no_signature_never_exports_a_prepared_key_even_when_given_an_existing_key() {
    let source = dummy();
    assert!(source.operation_signer().into_prepared_key().is_none());
    let first = source.operation_signer();
    first.sign(b"public").unwrap();
    let reused =
        OperationSigner::with_prepared(&source, first.into_prepared_key().unwrap()).unwrap();
    assert!(reused.derivation_attempts.get() == 0);
    assert!(reused.into_prepared_key().is_none());
}

#[test]
fn native_key_rechecks_every_source_before_each_signature_and_never_signs_mismatch() {
    let source = dummy();
    let parsed = key::ParsedEd25519Key::new(&source).unwrap();
    for kind in 0..4 {
        let mut private = source.private.as_slice().to_vec();
        let mut public = source.public.clone();
        let mut scheme = source.signature_scheme;
        match kind {
            0 => private[0] ^= 1,
            1 => public[0] ^= 1,
            2 => scheme = SignatureScheme::ECDSA_SECP256R1_SHA256,
            _ => {
                private.pop();
            }
        }
        let changed = SignatureKeyPair::from_raw(scheme, private, public);
        let before = key::test_sign_calls();
        assert!(parsed.sign(&changed, b"public mismatch").is_err());
        assert_eq!(key::test_sign_calls(), before);
    }
    let before = key::test_sign_calls();
    for body in [b"public one".as_slice(), b"public two", b"public one"] {
        assert_eq!(
            parsed.sign(&source, body).unwrap(),
            source.sign(body).unwrap()
        );
    }
    assert_eq!(key::test_sign_calls(), before + 3);
}
#[test]
fn native_constructor_wrong_public_is_rejected_before_native_sign_call() {
    let source = dummy();
    let mut public = source.public.clone();
    public[0] ^= 1;
    let changed = SignatureKeyPair::from_raw(
        source.signature_scheme,
        source.private.as_slice().to_vec(),
        public,
    );
    let before = key::test_sign_calls();
    assert!(key::ParsedEd25519Key::new(&changed).is_err());
    assert_eq!(key::test_sign_calls(), before);
}
#[test]
fn native_key_variant_keeps_zeroizing_seed_and_move_only_owner_drop_contract() {
    fn require_drop<T: zeroize::ZeroizeOnDrop>() {}
    require_drop::<PreparedOperationSignerKey>();
    require_drop::<zeroize::Zeroizing<[u8; 32]>>();
    let source = dummy();
    let first = source.operation_signer();
    first.sign(b"public").unwrap();
    let prepared = first.into_prepared_key().unwrap();
    let reused = OperationSigner::with_prepared(&source, prepared).unwrap();
    assert_eq!(reused.derivation_attempts.get(), 0);
    assert!(reused.sign(b"public after move").is_ok());
    drop(reused);
    assert_eq!(source.operation_signer().derivation_attempts.get(), 0);
}
