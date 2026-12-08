/*
 * chrono-protocol
 * activation_binding.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_mls::{activation::*, binding::CredentialBinding, Snapshot};

fn owner() -> (Snapshot, OwnershipBinding) {
    let credential = CredentialBinding {
        environment: 1,
        account: [1; 16],
        device: [2; 16],
        identity_epoch: 2,
    }
    .encode()
    .unwrap();
    let state = Snapshot::bootstrap(&credential).unwrap();
    let key = state.public_identity().1.to_vec();
    let plan = OwnershipBinding {
        operation_id: vec![3; 16],
        old_identity_id: vec![4; 16],
        old_identity_epoch: 1,
        new_credential: credential,
        new_public_key: key,
        nonce: vec![5; 32],
        expires_at: 2000,
    };
    (state, plan)
}

#[test]
fn history_cipher_grant_binds_transition_watermark_archive_and_current_signer() {
    let (state, owner) = owner();
    let original = state.encode_secret().unwrap();
    let mut request = HistoryBlobGrantRequest {
        operation_id: vec![8; 16],
        activation_id: vec![9; 16],
        old_identity_id: vec![10; 16],
        new_identity_id: vec![11; 16],
        credential: owner.new_credential,
        public_key: owner.new_public_key,
        watermark: 100,
        archive_manifest_digest: vec![12; 32],
    };
    let mut expected = b"SafeTap-E2EE-History-Blob-Grant-v1\0".to_vec();
    expected.extend([8; 16]);
    expected.extend([9; 16]);
    expected.extend([10; 16]);
    expected.extend([11; 16]);
    expected.extend(100u64.to_be_bytes());
    expected.extend([12; 32]);
    assert!(request.signing_content().unwrap() == expected);
    let signature = state.sign_history_blob_grant(&request).unwrap();
    assert_eq!(signature.len(), 64);
    assert!(state.sign_enrollment(&expected).is_err());
    request.watermark = 101;
    assert!(signature != state.sign_history_blob_grant(&request).unwrap());
    request.archive_manifest_digest[0] ^= 1;
    assert!(signature != state.sign_history_blob_grant(&request).unwrap());
    request.new_identity_id = request.old_identity_id.clone();
    assert!(state.sign_history_blob_grant(&request).is_err());
    request.new_identity_id = vec![11; 16];
    request.public_key[0] ^= 1;
    assert!(state.sign_history_blob_grant(&request).is_err());
    assert!(original == state.encode_secret().unwrap());
}

#[test]
fn roster_codec_exact_295_bytes_rejects_sort_epoch_account_and_environment_aliases() {
    let identity = |account: u8, id: u8| KeyChangeRosterIdentity {
        account: vec![account; 16],
        identity_id: vec![id; 16],
        identity_epoch: 2,
        credential: CredentialBinding {
            environment: 1,
            account: [account; 16],
            device: [3; 16],
            identity_epoch: 2,
        }
        .encode()
        .unwrap(),
        public_key: vec![id; 32],
    };
    let roster = KeyChangeRoster {
        environment: 1,
        thread_id: vec![4; 16],
        old_group_id: vec![5; 16],
        old_generation: 6,
        identities: [identity(1, 7), identity(2, 8)],
    };
    let bytes = roster.canonical_bytes().unwrap();
    assert_eq!(bytes.len(), 295);
    let mut expected = b"STKEYCH1".to_vec();
    expected.push(1);
    expected.extend([4; 16]);
    expected.extend([5; 16]);
    expected.extend(6u64.to_be_bytes());
    for item in &roster.identities {
        expected.extend(&item.account);
        expected.extend(&item.identity_id);
        expected.extend(item.identity_epoch.to_be_bytes());
        expected.extend(&item.credential);
        expected.extend(&item.public_key);
    }
    expected.extend(1u16.to_be_bytes());
    expected.extend(1u16.to_be_bytes());
    assert!(bytes == expected);
    let mut bad = roster.clone();
    bad.identities.swap(0, 1);
    assert!(bad.canonical_bytes().is_err());
    bad = roster.clone();
    bad.identities[0].identity_epoch = 1;
    assert!(bad.canonical_bytes().is_err());
    bad = roster.clone();
    bad.identities[0].account[0] ^= 1;
    assert!(bad.canonical_bytes().is_err());
    bad = roster.clone();
    bad.environment = 2;
    assert!(bad.canonical_bytes().is_err());
    bad = roster.clone();
    bad.identities[0].identity_id = bad.identities[1].identity_id.clone();
    assert!(bad.canonical_bytes().is_err());
    bad = roster.clone();
    bad.old_generation = 0;
    assert!(bad.canonical_bytes().is_err());
    bad = roster.clone();
    bad.thread_id = vec![0; 16];
    assert!(bad.canonical_bytes().is_err());
    let mut json = serde_json::to_value(&roster).unwrap();
    json["profile"] = "unrecognized".into();
    assert!(serde_json::from_value::<KeyChangeRoster>(json).is_err());
}

#[test]
fn peer_key_confirmation_has_a_dedicated_domain_and_no_arbitrary_body() {
    let (state, plan) = owner();
    let original = state.encode_secret().unwrap();
    let mut request = KeyConfirmationRequest {
        operation_id: vec![8; 16],
        own_identity_id: vec![9; 16],
        credential: plan.new_credential,
        public_key: plan.new_public_key,
        roster_digest: vec![10; 32],
    };
    let mut expected = b"SafeTap-E2EE-Key-Confirmation-v1\0".to_vec();
    expected.extend([8; 16]);
    expected.extend([9; 16]);
    expected.extend([10; 32]);
    assert!(request.signing_content().unwrap() == expected);
    let signature = state.sign_key_confirmation(&request).unwrap();
    assert_eq!(signature.len(), 64);
    let mut verification = KeyConfirmationVerification {
        binding: serde_json::from_slice(&serde_json::to_vec(&request).unwrap()).unwrap(),
        signature: signature.clone(),
    };
    verify_key_confirmation(&verification).unwrap();
    verification.signature[0] ^= 1;
    assert!(verify_key_confirmation(&verification).is_err());
    verification.signature[0] ^= 1;
    verification.binding.operation_id[0] ^= 1;
    assert!(verify_key_confirmation(&verification).is_err());
    assert!(state.sign_enrollment(&expected).is_err());
    request.roster_digest[0] ^= 1;
    assert!(signature != state.sign_key_confirmation(&request).unwrap());
    request.credential[10] ^= 1;
    assert!(state.sign_key_confirmation(&request).is_err());
    request.credential[10] ^= 1;
    request.public_key[0] ^= 1;
    assert!(state.sign_key_confirmation(&request).is_err());
    request.public_key[0] ^= 1;
    request.roster_digest = vec![0; 32];
    assert!(state.sign_key_confirmation(&request).is_err());
    assert!(original == state.encode_secret().unwrap());
}

#[test]
fn ownership_sdk_signs_exact_domain_and_every_challenge_byte_is_bound() {
    let (state, plan) = owner();
    let original = state.encode_secret().unwrap();
    let content = plan.signing_content(1000).unwrap();
    let mut expected = b"SafeTap-E2EE-Activation-Ownership-v1\0".to_vec();
    expected.extend([3; 16]);
    expected.extend([4; 16]);
    expected.extend(1u64.to_be_bytes());
    expected.extend(&plan.new_credential);
    expected.extend(&plan.new_public_key);
    expected.extend([5; 32]);
    expected.extend(2000u64.to_be_bytes());
    assert!(content == expected);
    let mut request = OwnershipSignRequest {
        binding: plan,
        challenge: content.clone(),
        now_milliseconds: 1000,
    };
    let signature = state.sign_activation_ownership(&request).unwrap();
    assert_eq!(signature.len(), 64);
    assert!(signature == state.sign_activation_ownership(&request).unwrap());
    assert!(state.sign_enrollment(&content).is_err());
    for index in 0..content.len() {
        request.challenge[index] ^= 1;
        assert!(state.sign_activation_ownership(&request).is_err());
        request.challenge[index] ^= 1;
    }
    assert!(original == state.encode_secret().unwrap());
}

#[test]
fn ownership_rejects_unknown_binding_key_epoch_and_expiry() {
    let (state, plan) = owner();
    let content = plan.signing_content(1000).unwrap();
    let request = OwnershipSignRequest {
        binding: plan.clone(),
        challenge: content,
        now_milliseconds: 2000,
    };
    assert!(state.sign_activation_ownership(&request).is_err());
    for mut changed in [
        plan.clone(),
        plan.clone(),
        plan.clone(),
        plan.clone(),
        plan.clone(),
    ]
    .into_iter()
    .enumerate()
    {
        match changed.0 {
            0 => changed.1.old_identity_epoch = 2,
            1 => changed.1.new_public_key[0] ^= 1,
            2 => changed.1.new_credential[9] ^= 1,
            3 => changed.1.expires_at = 301_001,
            _ => changed.1.nonce.fill(0),
        }
        if let Ok(bytes) = changed.1.signing_content(1000) {
            assert!(state
                .sign_activation_ownership(&OwnershipSignRequest {
                    binding: changed.1,
                    challenge: bytes,
                    now_milliseconds: 1000
                })
                .is_err());
        }
    }
    let mut json = serde_json::to_value(&request).unwrap();
    json["binding"]["unrecognized_loss_ack"] = serde_json::json!(true);
    assert!(serde_json::from_value::<OwnershipSignRequest>(json).is_err());
}

#[test]
fn finalize_binds_fence_archive_presence_loss_ranges_and_full_journal_digest() {
    let (state, owner) = owner();
    let plan = FinalizeBinding {
        activation_id: owner.operation_id,
        challenge_id: vec![6; 16],
        old_identity_id: owner.old_identity_id,
        old_identity_epoch: 1,
        new_credential: owner.new_credential,
        new_public_key: owner.new_public_key,
        fence_generation: 7,
        prepared_digest: vec![8; 32],
        watermark_digest: vec![9; 32],
        archive_manifest_digest: Some(vec![10; 32]),
        loss_range_digest: None,
        nonce: vec![11; 32],
        expires_at: 2000,
    };
    let content = plan.signing_content(1000).unwrap();
    let mut expected = b"SafeTap-E2EE-Activation-Finalize-v1\0".to_vec();
    expected.extend([3; 16]);
    expected.extend([6; 16]);
    expected.extend([4; 16]);
    expected.extend(1u64.to_be_bytes());
    expected.extend(&plan.new_credential);
    expected.extend(&plan.new_public_key);
    expected.extend(7u64.to_be_bytes());
    expected.extend([8; 32]);
    expected.extend([9; 32]);
    expected.push(1);
    expected.extend([10; 32]);
    expected.push(0);
    expected.extend([11; 32]);
    expected.extend(2000u64.to_be_bytes());
    assert!(content == expected);
    let mut request = FinalizeSignRequest {
        binding: plan.clone(),
        challenge: content.clone(),
        now_milliseconds: 1000,
    };
    assert_eq!(state.sign_activation_finalize(&request).unwrap().len(), 64);
    for index in 0..content.len() {
        request.challenge[index] ^= 1;
        assert!(state.sign_activation_finalize(&request).is_err());
        request.challenge[index] ^= 1;
    }
    request.binding.loss_range_digest = Some(vec![12; 32]);
    assert!(state.sign_activation_finalize(&request).is_err());
    request.challenge = request.binding.signing_content(1000).unwrap();
    assert!(state.sign_activation_finalize(&request).is_ok());
    request.binding.archive_manifest_digest = None;
    assert!(state.sign_activation_finalize(&request).is_err());
    request.binding.fence_generation = 0;
    assert!(request.binding.signing_content(1000).is_err());
}
