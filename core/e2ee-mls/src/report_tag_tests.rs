/*
 * chrono-protocol
 * report_tag_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/08.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Report tag layout and rejections. Dummy keys only.
use crate::binding::{self, CredentialBinding, ReportTag, RoutingBinding};
use crate::report_tag::*;
use crate::Error;
use openmls_traits::{crypto::OpenMlsCrypto, OpenMlsProvider};

fn credential(n: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 2,
        account: [n; 16],
        device: [n + 20; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}

fn routing() -> RoutingBinding {
    RoutingBinding {
        version: 1,
        environment: 2,
        thread_id: vec![3; 16],
        group_id: vec![4; 16],
        group_generation: 1,
        mls_epoch: 1,
        sender_credential: credential(1),
        recipient_credential: credential(2),
        logical_id: vec![9; 16],
        attempt_id: vec![10; 16],
        blob_ids: vec![],
        delivery_class: 0,
    }
}

#[test]
fn signed_bytes_have_the_fixed_layout() {
    let c = commitment(&[7; 32], b"body").unwrap();
    let bytes = signed_bytes(&routing(), &c).unwrap();
    let mut expected = REPORT_TAG_DOMAIN.to_vec();
    expected.push(2);
    expected.extend_from_slice(&[3; 16]);
    expected.extend_from_slice(&credential(1));
    expected.extend_from_slice(&credential(2));
    expected.extend_from_slice(&[9; 16]);
    expected.extend_from_slice(&c);
    assert_eq!(bytes, expected);
    assert_eq!(
        bytes.len(),
        REPORT_TAG_DOMAIN.len() + 1 + 16 + 49 + 49 + 16 + 32
    );
    // commitment = SHA-256(domain ‖ nonce ‖ body)
    let digest = crate::ProfileProvider::default()
        .crypto()
        .hash(
            openmls_traits::types::HashType::Sha2_256,
            &[REPORT_COMMIT_DOMAIN, &[7; 32][..], b"body"].concat(),
        )
        .unwrap();
    assert_eq!(c.to_vec(), digest);
    assert_eq!(
        commitment(&[7; 31], b"body").err(),
        Some(Error::InvalidInput)
    );
}

#[test]
fn verification_binds_key_routing_body_and_nonce() {
    let provider = crate::ProfileProvider::default();
    let pair = openmls_basic_credential::SignatureKeyPair::new(crate::SUITE.signature_algorithm())
        .unwrap();
    let nonce = [5u8; 32];
    let signed = signed_bytes(&routing(), &commitment(&nonce, b"hello").unwrap()).unwrap();
    let signature = openmls_traits::signatures::Signer::sign(&pair, &signed).unwrap();
    verify(pair.public(), &routing(), &nonce, b"hello", &signature).unwrap();
    let other = openmls_basic_credential::SignatureKeyPair::new(crate::SUITE.signature_algorithm())
        .unwrap();
    assert!(
        verify(other.public(), &routing(), &nonce, b"hello", &signature).is_err(),
        "another key"
    );
    assert!(
        verify(pair.public(), &routing(), &[6; 32], b"hello", &signature).is_err(),
        "another nonce"
    );
    assert!(
        verify(pair.public(), &routing(), &nonce, b"hellp", &signature).is_err(),
        "another body"
    );
    for change in [
        |r: &mut RoutingBinding| r.recipient_credential = credential(3),
        |r: &mut RoutingBinding| r.sender_credential = credential(4),
        |r: &mut RoutingBinding| r.thread_id = vec![8; 16],
        |r: &mut RoutingBinding| r.logical_id = vec![1; 16],
        |r: &mut RoutingBinding| r.environment = 3,
    ] {
        let mut changed = routing();
        change(&mut changed);
        assert!(verify(pair.public(), &changed, &nonce, b"hello", &signature).is_err());
    }
    // Attempt id and epoch are outside the tag: a resend under a new attempt keeps the same evidence.
    let mut resent = routing();
    resent.attempt_id = vec![11; 16];
    resent.mls_epoch = 2;
    verify(pair.public(), &resent, &nonce, b"hello", &signature).unwrap();
    let _ = provider;
}

#[test]
fn envelopes_with_and_without_a_tag_decode_and_malformed_tags_are_rejected() {
    let r = routing();
    let routing_v = binding::ValidatedRouting::new(&r).unwrap();
    // Earlier senders: no tag.
    let plain = binding::encode_application_validated(&routing_v, b"old").unwrap();
    assert!(
        binding::decode_application_content_validated(&plain, &routing_v)
            .unwrap()
            .report
            .is_none()
    );
    let tagged = binding::encode_application_tagged_validated(
        &routing_v,
        b"new",
        &[],
        None,
        Some(ReportTag {
            nonce: vec![1; 32],
            signature: vec![2; 64],
        }),
    )
    .unwrap();
    let content = binding::decode_application_content_validated(&tagged, &routing_v).unwrap();
    assert_eq!(content.report.unwrap().signature, vec![2; 64]);
    for bad in [
        ReportTag {
            nonce: vec![1; 31],
            signature: vec![2; 64],
        },
        ReportTag {
            nonce: vec![1; 32],
            signature: vec![2; 63],
        },
    ] {
        let bytes =
            binding::encode_application_tagged_validated(&routing_v, b"new", &[], None, Some(bad))
                .unwrap();
        assert_eq!(
            binding::decode_application_content_validated(&bytes, &routing_v).err(),
            Some(Error::CryptoRejected)
        );
    }
}
