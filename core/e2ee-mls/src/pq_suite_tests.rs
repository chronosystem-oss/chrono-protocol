/*
 * chrono-protocol
 * pq_suite_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/05.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Suite 0x0010 (ML-KEM-768 + X25519, draft-ietf-mls-pq-ciphersuites-07): wire code point,
//! rejection of the previous classical suite, and message sizes against the limits.
//! Fresh dummy states only; secrets are never printed.
use super::*;
use openmls_rust_crypto::OpenMlsRustCrypto;

fn identity(v: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [v; 16],
        device: [v + 20; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}

#[test]
fn key_package_carries_suite_0x0010_and_verifies() {
    let bob = Snapshot::bootstrap(&identity(2)).unwrap();
    let wire = evaluate(&bob, Operation::KeyPackage).unwrap().wire.unwrap();
    // KeyPackage = version (u16) ‖ cipher_suite (u16) ‖ … (RFC 9420 §10)
    assert_eq!(&wire[0..2], &[0x00, 0x01], "mls10");
    assert_eq!(&wire[2..4], &[0x00, 0x10], "draft-07 code point");
    let (id, public) = bob.public_identity();
    assert!(verify_key_package(&wire, id, public).is_ok());
    // ML-KEM-768 + X25519 public keys are 1216 bytes (init key and leaf encryption key).
    assert!(
        wire.len() > 2 * 1216 && wire.len() <= 16_384,
        "server KeyPackage limit"
    );
}

#[test]
fn classical_suite_key_package_is_rejected() {
    let suite = Ciphersuite::MLS_128_DHKEMX25519_AES128GCM_SHA256_Ed25519;
    let provider = OpenMlsRustCrypto::default();
    let signer = SignatureKeyPair::new(suite.signature_algorithm()).unwrap();
    let id = identity(3);
    let credential = CredentialWithKey {
        credential: BasicCredential::new(id.clone()).into(),
        signature_key: signer.to_public_vec().into(),
    };
    let package = KeyPackage::builder()
        .build(suite, &provider, &signer, credential)
        .unwrap();
    let wire = package.key_package().tls_serialize_detached().unwrap();
    assert_eq!(&wire[2..4], &[0x00, 0x01]);
    assert!(verify_key_package(&wire, &id, &signer.to_public_vec()).is_err());
}

#[test]
fn open_join_update_and_message_sizes_fit_the_limits() {
    let alice = Snapshot::bootstrap(&identity(1)).unwrap();
    let bob = Snapshot::bootstrap(&identity(2)).unwrap();
    let package = evaluate(&bob, Operation::KeyPackage).unwrap();
    let open = evaluate_pinned(
        &alice,
        Operation::Open {
            group_id: vec![7; 16],
            peer_identity: identity(2),
            key_package: package.wire.clone().unwrap(),
        },
        bob.public_identity().1,
    )
    .unwrap();
    let commit = open.wire.clone().unwrap();
    let welcome = open.welcome.clone().unwrap();
    let joined = evaluate_pinned(
        &package.next,
        Operation::Join {
            group_id: vec![7; 16],
            peer_identity: identity(1),
            welcome: welcome.clone(),
        },
        alice.public_identity().1,
    )
    .unwrap();
    let alice = evaluate_in_group(&open.next, &[7; 16], Operation::MergeAcceptedCommit)
        .unwrap()
        .prepared
        .next;
    let update = evaluate_in_group(&alice, &[7; 16], Operation::Update).unwrap();
    let update_wire = update.prepared.wire.clone().unwrap();
    let bob = evaluate_in_group(
        &joined.next,
        &[7; 16],
        Operation::ReceiveControl(update_wire.clone()),
    )
    .unwrap()
    .prepared
    .next;
    let alice = evaluate_in_group(
        &update.prepared.next,
        &[7; 16],
        Operation::MergeAcceptedCommit,
    )
    .unwrap()
    .prepared
    .next;
    let (sa, ea) =
        export_secret_in_group(&alice, &[7; 16], "Chrono test exporter v1", b"pq", 32).unwrap();
    let (sb, eb) =
        export_secret_in_group(&bob, &[7; 16], "Chrono test exporter v1", b"pq", 32).unwrap();
    assert!(
        sa == sb && ea == eb && ea == 2,
        "both members reach the same epoch after a PQ UpdatePath"
    );
    for (name, len) in [
        ("key_package", package.wire.as_ref().unwrap().len()),
        ("open_commit", commit.len()),
        ("welcome", welcome.len()),
        ("update_commit", update_wire.len()),
    ] {
        assert!(len <= MAX_WIRE, "{name}");
        // Recorded in the design doc (sizes only; no key material).
        eprintln!("pq-size {name} {len}");
    }
}
