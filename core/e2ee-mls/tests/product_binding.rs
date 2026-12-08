/*
 * chrono-protocol
 * product_binding.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Fresh dummy secrets only. Assertions never format plaintext or snapshots.
use chrono_protocol_mls::{
    binding::*, evaluate, evaluate_pinned, verify_key_package, Operation, Snapshot,
};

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

fn binding() -> RoutingBinding {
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

fn private_control(kind: u32) -> MessageControl {
    MessageControl {
        version: 1,
        kind,
        target_logical_id: vec![8; 16],
        revision: 1,
        emoji: if matches!(kind, 3 | 4) {
            "❤️".into()
        } else {
            String::new()
        },
    }
}

#[test]
fn legacy_message_canonical_bytes_are_identical_with_default_delivery_class() {
    let route = binding();
    let mut legacy = vec![8, 1, 16, 1, 26, 16];
    legacy.extend([3; 16]);
    legacy.extend([34, 16]);
    legacy.extend([4; 16]);
    legacy.extend([40, 1, 48, 1, 58, 49]);
    legacy.extend(credential(1));
    legacy.extend([66, 49]);
    legacy.extend(credential(2));
    legacy.extend([74, 16]);
    legacy.extend([5; 16]);
    legacy.extend([82, 16]);
    legacy.extend([6; 16]);
    assert!(legacy.len() == 182 && route.canonical_bytes().unwrap() == legacy);
    let mut envelope = vec![8, 1, 18, 0xb6, 1];
    envelope.extend(legacy.clone());
    envelope.extend([26, 5]);
    envelope.extend(b"dummy");
    assert!(encode_application(&route, b"dummy").unwrap() == envelope);
    let mut mutation = route;
    mutation.delivery_class = 1;
    legacy.extend([96, 1]);
    assert!(mutation.canonical_bytes().unwrap() == legacy);
}

#[test]
fn all_private_controls_survive_real_mls_and_return_typed_purpose() {
    for kind in 1..=5 {
        let (alice, bob) = pair();
        let control = private_control(kind);
        let mut route = binding();
        route.delivery_class = control.delivery_class();
        let body = if kind <= 2 {
            "公開dummy・edited".as_bytes().to_vec()
        } else {
            Vec::new()
        };
        let sent = evaluate(
            &alice,
            Operation::SendBoundControl {
                binding: route.clone(),
                body: body.clone(),
                attachments: vec![],
                control: control.clone(),
            },
        )
        .unwrap();
        let received = evaluate(
            &bob,
            Operation::ReceiveBound {
                binding: route,
                wire: sent.wire.unwrap(),
            },
        )
        .unwrap();
        assert!(received.plaintext == Some(body));
        assert!(received.control.as_ref() == Some(&control));
        assert!(received.attachments.as_ref().is_some_and(Vec::is_empty));
    }
}

#[test]
fn outer_class_tampering_cannot_decrypt_or_advance_provider_state() {
    let (alice, bob) = pair();
    let unchanged = bob.encode_secret().unwrap();
    let mut route = binding();
    route.delivery_class = 1;
    let sent = evaluate(
        &alice,
        Operation::SendBoundControl {
            binding: route.clone(),
            body: vec![],
            attachments: vec![],
            control: private_control(5),
        },
    )
    .unwrap();
    let mut altered = route.clone();
    altered.delivery_class = 0;
    assert!(evaluate(
        &bob,
        Operation::ReceiveBound {
            binding: altered,
            wire: sent.wire.clone().unwrap()
        }
    )
    .is_err());
    assert!(bob.encode_secret().unwrap() == unchanged);
    assert!(evaluate(
        &bob,
        Operation::ReceiveBound {
            binding: route,
            wire: sent.wire.unwrap()
        }
    )
    .is_ok());
}

#[test]
fn private_control_rejects_invalid_purpose_fields_and_silent_discard() {
    for kind in 1..=5 {
        let mut route = binding();
        let control = private_control(kind);
        route.delivery_class = control.delivery_class();
        let body = if kind <= 2 { b"dummy".as_slice() } else { &[] };
        let encoded = encode_application_event(&route, body, &[], Some(&control)).unwrap();
        assert!(decode_application(&encoded, &route).is_err());
        let mut unknown = encoded.clone();
        unknown.extend([48, 1]);
        assert!(decode_application_content(&unknown, &route).is_err());
        let mut invalid = control.clone();
        invalid.revision = 0;
        assert!(encode_application_event(&route, body, &[], Some(&invalid)).is_err());
        invalid = control.clone();
        invalid.target_logical_id = route.logical_id.clone();
        assert!(encode_application_event(&route, body, &[], Some(&invalid)).is_err());
        invalid = control.clone();
        invalid.kind = 99;
        assert!(encode_application_event(&route, body, &[], Some(&invalid)).is_err());
        invalid = control.clone();
        invalid.emoji = "unapproved".into();
        assert!(encode_application_event(&route, body, &[], Some(&invalid)).is_err());
        let mut wrong_class = route.clone();
        wrong_class.delivery_class ^= 1;
        assert!(encode_application_event(&wrong_class, body, &[], Some(&control)).is_err());
        if kind >= 3 {
            assert!(
                encode_application_event(&route, b"unexpected body", &[], Some(&control)).is_err()
            );
        }
    }
    let mut route = binding();
    route.delivery_class = 1;
    assert!(encode_application(&route, b"untyped mutation").is_err());
}

fn pair() -> (Snapshot, Snapshot) {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let package = evaluate(&bob, Operation::KeyPackage).unwrap();
    let open = evaluate_pinned(
        &alice,
        Operation::Open {
            group_id: vec![4; 16],
            peer_identity: credential(2),
            key_package: package.wire.unwrap(),
        },
        bob.public_identity().1,
    )
    .unwrap();
    let bob = evaluate_pinned(
        &package.next,
        Operation::Join {
            group_id: vec![4; 16],
            peer_identity: credential(1),
            welcome: open.welcome.unwrap(),
        },
        alice.public_identity().1,
    )
    .unwrap();
    (
        evaluate(&open.next, Operation::MergeAcceptedCommit)
            .unwrap()
            .next,
        bob.next,
    )
}

#[test]
fn credential_codec_is_fixed_and_rejects_invalid_scopes() {
    let bytes = credential(1);
    assert!(bytes.len() == 49 && &bytes[..8] == b"STIDENT1");
    assert!(CredentialBinding::decode(&bytes).unwrap().encode().unwrap() == bytes);
    for index in [0, 8, 48] {
        let mut changed = bytes.clone();
        changed[index] = 0;
        assert!(CredentialBinding::decode(&changed).is_err());
    }
    assert!(CredentialBinding::decode(&bytes[..48]).is_err());
    let mut changed = bytes;
    changed[9..25].fill(0);
    assert!(CredentialBinding::decode(&changed).is_err());
}

#[test]
fn enrollment_signs_only_own_exact_domain_key_and_credential() {
    let state = Snapshot::bootstrap(&credential(1)).unwrap();
    let before = state.encode_secret().unwrap();
    let mut input = ENROLLMENT_DOMAIN.to_vec();
    input.extend([3; 16]);
    input.extend(credential(1));
    input.extend(state.public_identity().1);
    input.extend([4; 32]);
    input.extend(123456789_u64.to_be_bytes());
    assert!(state.sign_enrollment(&input).unwrap().len() == 64);
    for index in [
        0,
        ENROLLMENT_DOMAIN.len() + 16,
        ENROLLMENT_DOMAIN.len() + 16 + 49,
    ] {
        let mut changed = input.clone();
        changed[index] ^= 1;
        assert!(state.sign_enrollment(&changed).is_err());
    }
    assert!(state.sign_enrollment(&input[..input.len() - 1]).is_err());
    assert!(state.encode_secret().unwrap() == before);
}

#[test]
fn public_package_validation_checks_credential_and_pinned_key() {
    let state = Snapshot::bootstrap(&credential(2)).unwrap();
    let package = evaluate(&state, Operation::KeyPackage)
        .unwrap()
        .wire
        .unwrap();
    let key = state.public_identity().1;
    assert!(
        verify_key_package(&package, &credential(2), key)
            .unwrap()
            .len()
            == 32
    );
    assert!(verify_key_package(&package, &credential(1), key).is_err());
    assert!(verify_key_package(&package, &credential(2), &[7; 32]).is_err());
    let mut changed = package;
    let last = changed.len() - 1;
    changed[last] ^= 1;
    assert!(verify_key_package(&changed, &credential(2), key).is_err());
}

#[test]
fn production_identity_cannot_use_unpinned_open_or_raw_application() {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let package = evaluate(&bob, Operation::KeyPackage).unwrap();
    assert!(evaluate(
        &alice,
        Operation::Open {
            group_id: vec![4; 16],
            peer_identity: credential(2),
            key_package: package.wire.unwrap()
        }
    )
    .is_err());
    let (a, _) = pair();
    assert!(evaluate(&a, Operation::Send(b"dummy-product-raw-forbidden".to_vec())).is_err());
}

#[test]
fn wrong_directory_pin_cannot_join_and_does_not_mutate_secret_state() {
    let alice = Snapshot::bootstrap(&credential(1)).unwrap();
    let bob = Snapshot::bootstrap(&credential(2)).unwrap();
    let package = evaluate(&bob, Operation::KeyPackage).unwrap();
    let before = package.next.encode_secret().unwrap();
    let open = evaluate_pinned(
        &alice,
        Operation::Open {
            group_id: vec![4; 16],
            peer_identity: credential(2),
            key_package: package.wire.unwrap(),
        },
        bob.public_identity().1,
    )
    .unwrap();
    assert!(evaluate_pinned(
        &package.next,
        Operation::Join {
            group_id: vec![4; 16],
            peer_identity: credential(1),
            welcome: open.welcome.unwrap()
        },
        &[7; 32]
    )
    .is_err());
    assert!(package.next.encode_secret().unwrap() == before);
}

#[test]
fn bound_multilingual_application_and_fresh_commit_reply_succeed() {
    let (a, b) = pair();
    let body = "dummy-bound-body ありがとう🙂 مرحبا Français"
        .as_bytes()
        .to_vec();
    let a = evaluate(
        &a,
        Operation::SendBound {
            binding: binding(),
            body: body.clone(),
        },
    )
    .unwrap();
    let b = evaluate(
        &b,
        Operation::ReceiveBound {
            binding: binding(),
            wire: a.wire.unwrap(),
        },
    )
    .unwrap();
    assert!(b.plaintext == Some(body));
    let update = evaluate(&a.next, Operation::Update).unwrap();
    let b = evaluate(&b.next, Operation::Receive(update.wire.unwrap())).unwrap();
    let a = evaluate(&update.next, Operation::MergeAcceptedCommit).unwrap();
    let mut reply = binding();
    reply.mls_epoch = 2;
    reply.logical_id[0] = 11;
    reply.attempt_id[0] = 12;
    std::mem::swap(
        &mut reply.sender_credential,
        &mut reply.recipient_credential,
    );
    let b = evaluate(
        &b.next,
        Operation::SendBound {
            binding: reply.clone(),
            body: b"dummy-bound-reply".to_vec(),
        },
    )
    .unwrap();
    let a = evaluate(
        &a.next,
        Operation::ReceiveBound {
            binding: reply,
            wire: b.wire.unwrap(),
        },
    )
    .unwrap();
    assert!(a.plaintext == Some(b"dummy-bound-reply".to_vec()));
}

#[test]
fn altered_outer_route_cannot_decrypt_or_advance_snapshot() {
    let (a, b) = pair();
    let a = evaluate(
        &a,
        Operation::SendBound {
            binding: binding(),
            body: b"dummy-bound-canary".to_vec(),
        },
    )
    .unwrap();
    let wire = a.wire.unwrap();
    let before = b.encode_secret().unwrap();
    let mut variants = Vec::new();
    for field in [0, 1, 2, 3] {
        let mut route = binding();
        match field {
            0 => route.thread_id[0] ^= 1,
            1 => route.logical_id[0] ^= 1,
            2 => route.attempt_id[0] ^= 1,
            _ => route.group_generation += 1,
        }
        variants.push(route);
    }
    let mut wrong = binding();
    wrong.sender_credential[48] += 1;
    variants.push(wrong);
    for route in variants {
        assert!(evaluate(
            &b,
            Operation::ReceiveBound {
                binding: route,
                wire: wire.clone()
            }
        )
        .is_err());
        assert!(b.encode_secret().unwrap() == before);
    }
    let received = evaluate(
        &b,
        Operation::ReceiveBound {
            binding: binding(),
            wire: wire.clone(),
        },
    )
    .unwrap();
    assert!(received.plaintext.is_some());
    assert!(evaluate(
        &received.next,
        Operation::ReceiveBound {
            binding: binding(),
            wire
        }
    )
    .is_err());
}

#[test]
fn envelope_rejects_unknown_duplicate_trailing_and_nontext_payload() {
    let route = binding();
    let bytes = encode_application(&route, b"dummy-codec-body").unwrap();
    assert!(decode_application(&bytes, &route).is_ok());
    for tail in [&[8_u8, 1][..], &[32_u8, 1], &[255_u8]] {
        let mut changed = bytes.clone();
        changed.extend(tail);
        assert!(decode_application(&changed, &route).is_err());
    }
    assert!(decode_application(&bytes[..bytes.len() - 1], &route).is_err());
    assert!(encode_application(&route, &[255]).is_err());
    assert!(encode_application(&route, b" \n ").is_err());
    assert!(encode_application(&route, &vec![b'a'; 2001]).is_err());
}

#[test]
fn hundred_conversations_share_provider_without_cloning_init_inventory() {
    let mut owner = Snapshot::bootstrap(&credential(1)).unwrap();
    let mut peers = Vec::new();
    for index in 0_u8..100 {
        let peer = Snapshot::bootstrap(&credential(index + 2)).unwrap();
        let kp = evaluate(&peer, Operation::KeyPackage).unwrap();
        let group_id = vec![index + 1; 16];
        let open = evaluate_pinned(
            &owner,
            Operation::Open {
                group_id: group_id.clone(),
                peer_identity: credential(index + 2),
                key_package: kp.wire.unwrap(),
            },
            peer.public_identity().1,
        )
        .unwrap();
        let joined = evaluate_pinned(
            &kp.next,
            Operation::Join {
                group_id,
                peer_identity: credential(1),
                welcome: open.welcome.unwrap(),
            },
            owner.public_identity().1,
        )
        .unwrap();
        owner = evaluate(&open.next, Operation::MergeAcceptedCommit)
            .unwrap()
            .next;
        peers.push(joined.next);
    }
    let encoded = owner.encode_secret().unwrap();
    owner = Snapshot::decode_secret(&encoded).unwrap();
    for index in [0_usize, 50, 99] {
        owner = evaluate(&owner, Operation::SelectGroup(vec![index as u8 + 1; 16]))
            .unwrap()
            .next;
        let mut route = binding();
        route.group_id = vec![index as u8 + 1; 16];
        route.thread_id = vec![index as u8 + 1; 16];
        route.recipient_credential = credential(index as u8 + 2);
        let send = evaluate(
            &owner,
            Operation::SendBound {
                binding: route.clone(),
                body: b"dummy-hundred-groups".to_vec(),
            },
        )
        .unwrap();
        let received = evaluate(
            &peers[index],
            Operation::ReceiveBound {
                binding: route,
                wire: send.wire.unwrap(),
            },
        )
        .unwrap();
        assert!(received.plaintext == Some(b"dummy-hundred-groups".to_vec()));
        owner = send.next;
        peers[index] = received.next;
    }
    let before = owner.encode_secret().unwrap();
    assert!(evaluate(&owner, Operation::SelectGroup(vec![255; 16])).is_err());
    assert!(owner.encode_secret().unwrap() == before);
}

fn attachment() -> AttachmentManifest {
    AttachmentManifest {
        blob_id: vec![8; 16],
        representation_id: vec![9; 16],
        content_key: vec![10; 32],
        cipher_sha256: vec![11; 32],
        plaintext_length: 1024,
        file_name: "写真.jpg".into(),
        mime_type: "image/jpeg".into(),
        width: 100,
        height: 100,
        duration_ms: 0,
        format_version: 1,
        thumbnail: None,
    }
}

#[test]
fn private_attachment_manifest_roundtrip_authenticates_keys_and_route() {
    let (alice, bob) = pair();
    let manifest = attachment();
    let mut route = binding();
    route.blob_ids = vec![manifest.blob_id.clone()];
    let sent = evaluate(
        &alice,
        Operation::SendBoundAttachments {
            binding: route.clone(),
            body: vec![],
            attachments: vec![manifest.clone()],
        },
    )
    .unwrap();
    let wire = sent.wire.unwrap();
    // A raw content key never appears in the encrypted transport bytes.
    assert!(!wire.windows(32).any(|w| w == manifest.content_key));
    let before = bob.encode_secret().unwrap();
    let mut wrong = route.clone();
    wrong.logical_id = vec![90; 16];
    assert!(evaluate(
        &bob,
        Operation::ReceiveBound {
            binding: wrong,
            wire: wire.clone()
        }
    )
    .is_err());
    assert!(bob.encode_secret().unwrap() == before);
    let received = evaluate(
        &bob,
        Operation::ReceiveBound {
            binding: route.clone(),
            wire,
        },
    )
    .unwrap();
    assert!(received.plaintext.unwrap().is_empty());
    let manifests = received.attachments.unwrap();
    assert!(manifests.len() == 1 && manifests[0] == manifest);
}

fn attachment_route(items: &[AttachmentManifest]) -> RoutingBinding {
    let mut route = binding();
    for item in items {
        route.blob_ids.push(item.blob_id.clone());
        if let Some(t) = &item.thumbnail {
            route.blob_ids.push(t.blob_id.clone());
        }
    }
    route.blob_ids.sort();
    route
}

#[test]
fn attachment_profile_rejects_limits_paths_duplicates_and_silent_key_loss() {
    let m = attachment();
    let bytes = encode_application_content(
        &attachment_route(std::slice::from_ref(&m)),
        b"",
        std::slice::from_ref(&m),
    )
    .unwrap();
    assert!(decode_application(&bytes, &attachment_route(std::slice::from_ref(&m))).is_err());
    assert!(
        decode_application_content(&bytes, &attachment_route(std::slice::from_ref(&m)))
            .unwrap()
            .attachments[0]
            == m
    );
    assert!(encode_application_content(
        &attachment_route(std::slice::from_ref(&m)),
        b"",
        &[m.clone(), m.clone()]
    )
    .is_err());
    assert!(
        encode_application_content(&attachment_route(std::slice::from_ref(&m)), b"", &[]).is_err()
    );
    for bad in ["../x", "a/b", "a\\b", "\n", ".", ".."] {
        let mut changed = m.clone();
        changed.file_name = bad.into();
        assert!(changed.validate().is_err());
    }
    for size in [0, 10 * 1024 * 1024 + 1, u64::MAX] {
        let mut changed = m.clone();
        changed.plaintext_length = size;
        assert!(changed.validate().is_err());
    }
    let mut changed = m.clone();
    changed.content_key.fill(0);
    assert!(changed.validate().is_err());
    let mut changed = m.clone();
    changed.height = 0;
    assert!(changed.validate().is_err());
    let mut changed = m.clone();
    changed.mime_type = "text/html\r\nX:evil".into();
    assert!(changed.validate().is_err());
    let mut changed = m.clone();
    changed.format_version = 2;
    assert!(changed.validate().is_err());
    let mut unknown = bytes;
    unknown.extend([0x28, 1]);
    assert!(
        decode_application_content(&unknown, &attachment_route(std::slice::from_ref(&m))).is_err()
    );
    let mut seven = vec![];
    for index in 1..=7 {
        let mut item = m.clone();
        item.blob_id.fill(index);
        item.representation_id.fill(index + 10);
        seven.push(item);
    }
    assert!(
        encode_application_content(&attachment_route(std::slice::from_ref(&m)), b"", &seven)
            .is_err()
    );
}

#[test]
fn six_user_attachments_can_each_have_an_independent_authenticated_preview() {
    let mut items = vec![];
    for index in 1..=6 {
        let mut m = attachment();
        m.blob_id.fill(index);
        m.representation_id.fill(index);
        m.content_key.fill(index);
        m.thumbnail = Some(Box::new(ThumbnailManifest {
            blob_id: vec![index + 10; 16],
            representation_id: vec![index + 10; 16],
            content_key: vec![index + 10; 32],
            cipher_sha256: vec![index + 20; 32],
            plaintext_length: 1024,
            width: 100,
            height: 100,
            mime_type: "image/jpeg".into(),
        }));
        items.push(m);
    }
    let bytes =
        encode_application_content(&attachment_route(&items), &vec![b'a'; 2000], &items).unwrap();
    let decoded = decode_application_content(&bytes, &attachment_route(&items)).unwrap();
    assert!(decoded.attachments == items);
    let mut bad = items.clone();
    bad[0].thumbnail.as_mut().unwrap().content_key = bad[0].content_key.clone();
    assert!(encode_application_content(&attachment_route(&items), b"", &bad).is_err());
    let mut bad = items.clone();
    bad[1].thumbnail.as_mut().unwrap().blob_id = items[0].blob_id.clone();
    assert!(encode_application_content(&attachment_route(&items), b"", &bad).is_err());
    let mut bad = items.clone();
    bad[0].thumbnail.as_mut().unwrap().plaintext_length = 1024 * 1024 + 1;
    assert!(encode_application_content(&attachment_route(&items), b"", &bad).is_err());
}

#[test]
fn shared_incremental_attachment_validator_does_not_consume_failed_pushes() {
    let mut set = chrono_protocol_codec::AttachmentSetValidator::default();
    let first = attachment();
    set.push(&first).unwrap();
    assert!(set.push(&first).is_err());
    for index in 1..=5 {
        let mut next = first.clone();
        next.blob_id.fill(index);
        next.representation_id.fill(index);
        next.content_key.fill(index);
        set.push(&next).unwrap();
    }
    let mut seventh = first.clone();
    seventh.blob_id.fill(90);
    seventh.representation_id.fill(90);
    seventh.content_key.fill(90);
    assert!(set.push(&seventh).is_err());
}

#[test]
fn public_blob_references_are_sorted_unique_and_exactly_authenticated_with_the_manifest() {
    let manifest = attachment();
    let route = attachment_route(std::slice::from_ref(&manifest));
    assert!(encode_application_content(&route, b"", std::slice::from_ref(&manifest)).is_ok());
    assert!(encode_application_content(&binding(), b"", std::slice::from_ref(&manifest)).is_err());
    let mut wrong = route.clone();
    wrong.blob_ids = vec![vec![90; 16]];
    assert!(encode_application_content(&wrong, b"", std::slice::from_ref(&manifest)).is_err());
    for invalid in [
        vec![vec![1; 16], vec![1; 16]],
        vec![vec![2; 16], vec![1; 16]],
        vec![vec![0; 16]],
        vec![vec![1; 15]],
        (1..=13).map(|b| vec![b; 16]).collect(),
    ] {
        let mut changed = route.clone();
        changed.blob_ids = invalid;
        assert!(changed.validate().is_err());
    }
    let (alice, bob) = pair();
    let sent = evaluate(
        &alice,
        Operation::SendBoundAttachments {
            binding: route.clone(),
            body: vec![],
            attachments: vec![manifest],
        },
    )
    .unwrap();
    let before = bob.encode_secret().unwrap();
    assert!(evaluate(
        &bob,
        Operation::ReceiveBound {
            binding: wrong,
            wire: sent.wire.clone().unwrap()
        }
    )
    .is_err());
    assert!(before == bob.encode_secret().unwrap());
    assert!(evaluate(
        &bob,
        Operation::ReceiveBound {
            binding: route,
            wire: sent.wire.unwrap()
        }
    )
    .is_ok());
}

#[test]
fn explicit_control_receive_rejects_application_without_advancing_and_reports_current_epoch() {
    let (alice, bob) = pair();
    let application = evaluate(
        &alice,
        Operation::SendBound {
            binding: binding(),
            body: b"dummy".to_vec(),
        },
    )
    .unwrap();
    assert!(application.epoch == Some(1));
    let before = bob.encode_secret().unwrap();
    assert!(evaluate(&bob, Operation::ReceiveControl(application.wire.unwrap())).is_err());
    assert!(before == bob.encode_secret().unwrap());
    let update = evaluate(&alice, Operation::Update).unwrap();
    assert!(update.epoch == Some(1));
    let received = evaluate(&bob, Operation::ReceiveControl(update.wire.unwrap())).unwrap();
    assert!(received.epoch == Some(2) && received.plaintext.is_none());
    let merged = evaluate(&update.next, Operation::MergeAcceptedCommit).unwrap();
    assert!(merged.epoch == Some(2));
    let selected = evaluate(&merged.next, Operation::SelectGroup(vec![4; 16])).unwrap();
    assert!(selected.epoch == Some(2));
}
