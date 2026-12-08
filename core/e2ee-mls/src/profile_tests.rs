/*
 * chrono-protocol
 * profile_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Fresh dummy states only. Never persist the keys or print snapshots.
use super::*;
use openmls_rust_crypto::OpenMlsRustCrypto;

type ProviderEntries = Vec<(Vec<u8>, Vec<u8>)>;

struct ForeignMaterial {
    key_package: Vec<u8>,
    welcome: Vec<u8>,
    sender_values: ProviderEntries,
    recipient_values: ProviderEntries,
}

fn foreign_material() -> ForeignMaterial {
    let suite = Ciphersuite::MLS_128_DHKEMP256_AES128GCM_SHA256_P256;
    let alice = OpenMlsRustCrypto::default();
    let bob = OpenMlsRustCrypto::default();
    let signer_a = SignatureKeyPair::new(suite.signature_algorithm()).unwrap();
    let signer_b = SignatureKeyPair::new(suite.signature_algorithm()).unwrap();
    let credential = |identity: &[u8], signer: &SignatureKeyPair| CredentialWithKey {
        credential: BasicCredential::new(identity.to_vec()).into(),
        signature_key: signer.to_public_vec().into(),
    };
    let package = KeyPackage::builder()
        .build(suite, &bob, &signer_b, credential(b"bob", &signer_b))
        .unwrap();
    let wire = package.key_package().tls_serialize_detached().unwrap();
    let config = MlsGroupCreateConfig::builder()
        .ciphersuite(suite)
        .use_ratchet_tree_extension(true)
        .build();
    let mut group = MlsGroup::new_with_group_id(
        &alice,
        &signer_a,
        &config,
        GroupId::from_slice(b"foreign-group"),
        credential(b"alice", &signer_a),
    )
    .unwrap();
    let (_, welcome, _) = group
        .add_members(&alice, &signer_a, &[package.key_package().clone()])
        .unwrap();
    let values = alice
        .storage()
        .values
        .read()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_ref().to_vec()))
        .collect();
    let recipient_values = bob
        .storage()
        .values
        .read()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_ref().to_vec()))
        .collect();
    let welcome_bytes = welcome.tls_serialize_detached().unwrap();
    // Positive control with exactly this Welcome and its matching init key.
    // Capture the store BEFORE staging can consume the one-time init key.
    let MlsMessageBodyIn::Welcome(invitation) = MlsMessageIn::tls_deserialize_exact(&welcome_bytes)
        .unwrap()
        .extract()
    else {
        panic!("expected public Welcome");
    };
    let joined = StagedWelcome::new_from_welcome(
        &bob,
        &MlsGroupJoinConfig::builder().build(),
        invitation,
        None,
    )
    .unwrap()
    .into_group(&bob)
    .unwrap();
    assert_eq!(joined.ciphersuite(), suite);
    ForeignMaterial {
        key_package: wire,
        welcome: welcome_bytes,
        sender_values: values,
        recipient_values,
    }
}

#[test]
fn valid_foreign_suite_keypackage_rejected_without_mutating_base() {
    let foreign = foreign_material();
    let alice = Snapshot::bootstrap(b"alice").unwrap();
    let before = alice.encode_secret().unwrap();
    assert!(matches!(
        evaluate(
            &alice,
            Operation::Open {
                group_id: b"test".to_vec(),
                peer_identity: b"bob".to_vec(),
                key_package: foreign.key_package
            }
        ),
        Err(Error::CryptoRejected)
    ));
    assert!(alice.encode_secret().unwrap() == before);
}

#[test]
fn valid_foreign_suite_welcome_rejected_without_mutating_base() {
    let foreign = foreign_material();
    let mut bob = Snapshot::bootstrap(b"bob").unwrap();
    // Keep the current profile signer, but provide the matching foreign
    // KeyPackage and private HPKE key so missing-key rejection cannot pass.
    bob.kv = SharedMap::try_from_iter(
        bob.kv.iter().map(|(k, v)| (k.clone(), v.clone())).chain(
            foreign
                .recipient_values
                .into_iter()
                .map(|(k, v)| (k, v.into())),
        ),
    )
    .unwrap();
    let before = bob.encode_secret().unwrap();
    assert!(matches!(
        evaluate(
            &bob,
            Operation::Join {
                group_id: b"foreign-group".to_vec(),
                peer_identity: b"alice".to_vec(),
                welcome: foreign.welcome
            }
        ),
        Err(Error::CryptoRejected)
    ));
    assert!(bob.encode_secret().unwrap() == before);
}

#[test]
fn foreign_group_secret_snapshot_is_rejected_on_restore() {
    let foreign = foreign_material();
    let mut snapshot = Snapshot::bootstrap(b"alice").unwrap();
    snapshot.group_id = Some(b"foreign-group".to_vec());
    snapshot.kv = SharedMap::try_from_iter(foreign.sender_values).unwrap();
    let bytes = snapshot.encode_secret().unwrap();
    assert!(matches!(
        Snapshot::decode_secret(&bytes),
        Err(Error::CryptoRejected)
    ));
    assert!(Snapshot::decode_secret(b"{invalid-json").is_err());
}

#[test]
fn malformed_open_join_receive_do_not_change_durable_snapshot() {
    let state = Snapshot::bootstrap(b"alice").unwrap();
    let before = state.encode_secret().unwrap();
    let cases = [
        Operation::Open {
            group_id: b"test".to_vec(),
            peer_identity: b"bob".to_vec(),
            key_package: vec![0; 7],
        },
        Operation::Join {
            group_id: b"test".to_vec(),
            peer_identity: b"bob".to_vec(),
            welcome: vec![0; 7],
        },
        Operation::Receive(vec![0; 7]),
    ];
    for operation in cases {
        assert!(evaluate(&state, operation).is_err());
        assert!(state.encode_secret().unwrap() == before);
    }
}
