/*
 * chrono-protocol
 * binding_validation_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Public dummy framing only. No private signing or ratchet state.
use super::*;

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
fn route() -> RoutingBinding {
    RoutingBinding {
        version: 1,
        environment: 1,
        thread_id: vec![3; 16],
        group_id: vec![4; 16],
        group_generation: 1,
        mls_epoch: 1,
        sender_credential: credential(1),
        recipient_credential: credential(2),
        logical_id: vec![5; 16],
        attempt_id: vec![6; 16],
        blob_ids: vec![],
        delivery_class: 0,
    }
}
fn attachment() -> AttachmentManifest {
    AttachmentManifest {
        blob_id: vec![10; 16],
        representation_id: vec![11; 16],
        content_key: vec![12; 32],
        cipher_sha256: vec![13; 32],
        plaintext_length: 1,
        file_name: "public.bin".into(),
        mime_type: "application/octet-stream".into(),
        width: 0,
        height: 0,
        duration_ms: 0,
        format_version: 1,
        thumbnail: None,
    }
}

#[test]
fn credential_validation_retains_exact_wire_and_all_integer_boundaries() {
    let bytes = credential(1);
    let mut expected = b"STIDENT1".to_vec();
    expected.push(1);
    expected.extend([1; 16]);
    expected.extend([21; 16]);
    expected.extend(1_u64.to_be_bytes());
    assert!(bytes.len() == 49 && bytes == expected);
    for epoch in [1, i64::MAX as u64] {
        let mut value = CredentialBinding::decode(&bytes).unwrap();
        value.identity_epoch = epoch;
        assert!(CredentialBinding::decode(&value.encode().unwrap()).unwrap() == value);
    }
    for (start, end, value) in [(8, 9, 0), (8, 9, 4), (9, 25, 0), (25, 41, 0), (41, 49, 0)] {
        let mut invalid = bytes.clone();
        invalid[start..end].fill(value);
        assert!(CredentialBinding::decode(&invalid).is_err());
    }
    let mut invalid = bytes.clone();
    invalid[41..49].copy_from_slice(&(i64::MAX as u64 + 1).to_be_bytes());
    assert!(CredentialBinding::decode(&invalid).is_err());
    invalid = bytes.clone();
    invalid[0] ^= 1;
    assert!(CredentialBinding::decode(&invalid).is_err());
    assert!(CredentialBinding::decode(&bytes[..48]).is_err());
    let mut long = bytes;
    long.push(0);
    assert!(CredentialBinding::decode(&long).is_err());
}

#[test]
fn token_preserves_body_only_golden_wire_and_roundtrip() {
    let binding = route();
    let token = ValidatedRouting::new(&binding).unwrap();
    assert!(std::ptr::eq(token.binding(), &binding));
    let mut canonical = vec![8, 1, 16, 1, 26, 16];
    canonical.extend([3; 16]);
    canonical.extend([34, 16]);
    canonical.extend([4; 16]);
    canonical.extend([40, 1, 48, 1, 58, 49]);
    canonical.extend(credential(1));
    canonical.extend([66, 49]);
    canonical.extend(credential(2));
    canonical.extend([74, 16]);
    canonical.extend([5; 16]);
    canonical.extend([82, 16]);
    canonical.extend([6; 16]);
    assert!(canonical.len() == 182 && token.canonical() == canonical);
    let mut golden = vec![8, 1, 18, 0xb6, 1];
    golden.extend(canonical);
    golden.extend([26, 5]);
    golden.extend(b"dummy");
    assert!(encode_application_validated(&token, b"dummy").unwrap() == golden);
    assert!(encode_application(&binding, b"dummy").unwrap() == golden);
    assert!(decode_application_validated(&golden, &token).unwrap() == b"dummy");
}

#[test]
fn token_constructor_rejects_invalid_routing_and_credential_pins() {
    let base = route();
    let mut invalid = Vec::new();
    macro_rules! changed {
        ($field:ident, $value:expr) => {{
            let mut value = base.clone();
            value.$field = $value;
            invalid.push(value);
        }};
    }
    changed!(version, 2);
    changed!(environment, 2);
    changed!(delivery_class, 2);
    changed!(group_generation, 0);
    changed!(group_generation, i64::MAX as u64 + 1);
    changed!(mls_epoch, 0);
    changed!(mls_epoch, i64::MAX as u64 + 1);
    changed!(thread_id, vec![0; 16]);
    changed!(group_id, vec![4; 15]);
    changed!(logical_id, vec![0; 16]);
    changed!(attempt_id, vec![6; 17]);
    changed!(sender_credential, vec![1; 49]);
    changed!(recipient_credential, base.sender_credential.clone());
    let mut peer = CredentialBinding::decode(&base.recipient_credential).unwrap();
    peer.device = [21; 16];
    changed!(recipient_credential, peer.encode().unwrap());
    changed!(blob_ids, vec![vec![0; 16]]);
    changed!(blob_ids, vec![vec![8; 16], vec![8; 16]]);
    changed!(blob_ids, vec![vec![9; 16], vec![8; 16]]);
    changed!(blob_ids, (1..=13).map(|i| vec![i; 16]).collect());
    for binding in invalid {
        assert!(ValidatedRouting::new(&binding).is_err());
        assert!(encode_application(&binding, b"dummy").is_err());
    }
}

#[test]
fn token_receive_still_rejects_inner_outer_mismatch_and_noncanonical_envelope() {
    let binding = route();
    let token = ValidatedRouting::new(&binding).unwrap();
    let bytes = encode_application_validated(&token, b"dummy").unwrap();
    let mut other = binding.clone();
    other.attempt_id = vec![7; 16];
    assert!(
        decode_application_content_validated(&bytes, &ValidatedRouting::new(&other).unwrap())
            .is_err()
    );
    for altered in [
        {
            let mut v = bytes.clone();
            v.extend([0x98, 0x06, 1]);
            v
        }, // unknown field 99
        {
            let mut v = vec![8, 1];
            v.extend(&bytes);
            v
        }, // duplicate scalar
        {
            let mut v = bytes.clone();
            v.pop();
            v
        },
        vec![0; MAX_ENVELOPE + 1],
    ] {
        assert!(decode_application_content_validated(&altered, &token).is_err());
    }
    let mut envelope = ApplicationEnvelope::decode(bytes.as_slice()).unwrap();
    envelope.version = 2;
    assert!(decode_application_content_validated(&envelope.encode_to_vec(), &token).is_err());
    envelope.version = 1;
    envelope.body = vec![0xff];
    assert!(decode_application_content_validated(&envelope.encode_to_vec(), &token).is_err());
}

#[test]
fn token_does_not_bypass_control_purpose_or_body_validation() {
    for kind in 1..=5 {
        let control = MessageControl {
            version: 1,
            kind,
            target_logical_id: vec![8; 16],
            revision: 1,
            emoji: if matches!(kind, 3 | 4) {
                "👍".into()
            } else {
                String::new()
            },
        };
        let mut binding = route();
        binding.delivery_class = control.delivery_class();
        let token = ValidatedRouting::new(&binding).unwrap();
        let body = if kind <= 2 { b"dummy".as_slice() } else { &[] };
        let bytes = encode_application_event_validated(&token, body, &[], Some(&control)).unwrap();
        let decoded = decode_application_content_validated(&bytes, &token).unwrap();
        assert!(decoded.control.as_ref() == Some(&control));
        assert!(decode_application_validated(&bytes, &token).is_err());
        let mut wrong = control.clone();
        wrong.target_logical_id = binding.logical_id.clone();
        assert!(encode_application_event_validated(&token, body, &[], Some(&wrong)).is_err());
        wrong = control.clone();
        wrong.revision = 0;
        assert!(encode_application_event_validated(&token, body, &[], Some(&wrong)).is_err());
        if kind >= 3 {
            assert!(
                encode_application_event_validated(&token, b"smuggled", &[], Some(&control))
                    .is_err()
            );
        }
    }
    let binding = route();
    let token = ValidatedRouting::new(&binding).unwrap();
    for body in [vec![], b" \n\t".to_vec(), vec![0xff], vec![b'a'; 2001]] {
        assert!(encode_application_validated(&token, &body).is_err());
    }
}

#[test]
fn token_still_validates_private_manifest_and_exact_public_blob_references() {
    let manifest = attachment();
    let mut binding = route();
    binding.blob_ids = vec![manifest.blob_id.clone()];
    let token = ValidatedRouting::new(&binding).unwrap();
    let bytes =
        encode_application_content_validated(&token, &[], std::slice::from_ref(&manifest)).unwrap();
    let decoded = decode_application_content_validated(&bytes, &token).unwrap();
    assert!(decoded.attachments.len() == 1);
    assert!(decode_application_validated(&bytes, &token).is_err());
    assert!(encode_application_validated(&token, b"missing manifest").is_err());
    let mut invalid = manifest.clone();
    invalid.content_key = vec![0; 32];
    assert!(encode_application_content_validated(&token, &[], &[invalid]).is_err());
    let mut envelope = ApplicationEnvelope::decode(bytes.as_slice()).unwrap();
    envelope.attachments[0].blob_id = vec![14; 16];
    assert!(decode_application_content_validated(&envelope.encode_to_vec(), &token).is_err());
}
