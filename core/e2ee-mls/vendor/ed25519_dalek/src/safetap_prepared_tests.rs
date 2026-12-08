// Created by Kimiharu Miyakoshi on 2026/10/29.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: BSD-3-Clause
//! Differential tests for the actual optional aarch64 prepared verifier.
use super::*;
use crate::{Signer, SigningKey};
use curve25519_dalek::{constants::{ED25519_BASEPOINT_POINT, EIGHT_TORSION}, scalar::Scalar};
use sha2::Digest;

#[test]
fn prepared_path_is_enabled_and_matches_strict_on_valid_and_invalid_signatures() {
    let signer = SigningKey::from_bytes(&[7; 32]);
    let key = signer.verifying_key();
    let prepared = PreparedVerifyingKey::new(key);
    assert!(prepared.preparation_enabled());
    let message = b"public prepared differential fixture";
    let signature = signer.sign(message);
    assert!(prepared.verify_strict(message, &signature).is_ok());
    assert!(prepared.verify_strict(b"changed", &signature).is_err());
    let mut changed = signature.to_bytes();
    changed[32..].fill(0xff);
    for signature in [signature, ed25519::Signature::from_bytes(&changed)] {
        for input in [message.as_slice(), b"changed".as_slice()] {
            assert_eq!(prepared.verify_strict(input, &signature).is_ok(), key.verify_strict(input, &signature).is_ok());
        }
    }
}

#[test]
fn mixed_order_public_keys_match_strict_for_accepted_and_rejected_equations() {
    // Public dummy scalar equations. Neither verifier is used as the oracle for
    // the expected torsion action: [k]T must be identity for S*B - k*A == R.
    let a = Scalar::from(3u64);
    let r = Scalar::from(7u64);
    let r_bytes = (ED25519_BASEPOINT_POINT * r).compress().to_bytes();
    for (index,torsion) in EIGHT_TORSION.iter().enumerate() {
        let public = (ED25519_BASEPOINT_POINT * a + torsion).compress().to_bytes();
        let key = VerifyingKey::from_bytes(&public).unwrap();
        let prepared = PreparedVerifyingKey::new(key);
        assert!(prepared.preparation_enabled());
        let mut accepted = 0;
        let mut rejected = 0;
        for nonce in 0..256u16 {
            let message = nonce.to_be_bytes();
            let k = Scalar::from_hash(Sha512::new().chain_update(r_bytes).chain_update(public).chain_update(message));
            let signature = ed25519::Signature::from_components(r_bytes, (r+k*a).to_bytes());
            let expected = (torsion * k).compress().to_bytes() == curve25519_dalek::edwards::EdwardsPoint::default().compress().to_bytes();
            let original = key.verify_strict(&message, &signature).is_ok();
            assert_eq!(original, expected);
            assert_eq!(prepared.verify_strict(&message, &signature).is_ok(), original);
            if original {accepted+=1;} else {rejected+=1;}
        }
        assert!(accepted>0);
        if index!=0 {assert!(rejected>0);}
    }
}
