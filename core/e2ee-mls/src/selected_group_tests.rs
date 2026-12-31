/*
 * chrono-protocol
 * selected_group_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Dynamic dummy secrets stay in RAM and are never formatted on assertion failure.
use super::*;
use zeroize::Zeroizing;
pub(super) fn identity(v: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [v; 16],
        device: [v + 20; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}
pub(super) fn route(group: u8) -> RoutingBinding {
    RoutingBinding {
        version: 1,
        environment: 1,
        thread_id: vec![90; 16],
        group_id: vec![group; 16],
        group_generation: 1,
        mls_epoch: 0,
        sender_credential: identity(1),
        recipient_credential: identity(2),
        logical_id: vec![91; 16],
        attempt_id: vec![92; 16],
        blob_ids: vec![],
        delivery_class: 0,
    }
}
pub(super) fn add_group(alice: Snapshot, bob: Snapshot, id: u8) -> (Snapshot, Snapshot) {
    let package = evaluate(&bob, Operation::KeyPackage).unwrap();
    let open = evaluate_pinned(
        &alice,
        Operation::Open {
            group_id: vec![id; 16],
            peer_identity: identity(2),
            key_package: package.wire.unwrap(),
        },
        bob.public_identity().1,
    )
    .unwrap();
    let joined = evaluate_pinned(
        &package.next,
        Operation::Join {
            group_id: vec![id; 16],
            peer_identity: identity(1),
            welcome: open.welcome.unwrap(),
        },
        alice.public_identity().1,
    )
    .unwrap();
    (
        evaluate_in_group(&open.next, &[id; 16], Operation::MergeAcceptedCommit)
            .unwrap()
            .prepared
            .next,
        joined.next,
    )
}
pub(super) fn pair() -> (Snapshot, Snapshot) {
    add_group(
        Snapshot::bootstrap(&identity(1)).unwrap(),
        Snapshot::bootstrap(&identity(2)).unwrap(),
        55,
    )
}
pub(super) fn encoded(state: &Snapshot) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(state.encode_secret().unwrap())
}
#[test]
fn selected_bound_roundtrip_matches_revisions_and_both_codecs() {
    let (alice, bob) = pair();
    let before = encoded(&alice);
    let sent = evaluate_in_group(
        &alice,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: b"public dummy".to_vec(),
        },
    )
    .unwrap();
    let effective = sent.effective_binding.unwrap();
    assert!(effective.mls_epoch == 1);
    assert!(
        sent.prepared.expected_revision == alice.revision + 1
            && sent.prepared.next.revision == alice.revision + 2
    );
    assert!(
        encoded(&alice).as_slice() == before.as_slice(),
        "base changed"
    );
    let selected = evaluate(&bob, Operation::SelectGroup(vec![55; 16])).unwrap();
    let bytes = sent.prepared.wire.unwrap();
    let legacy = evaluate(
        &selected.next,
        Operation::ReceiveBound {
            binding: effective.clone(),
            wire: bytes.clone(),
        },
    )
    .unwrap();
    for compact in [false, true] {
        let secret = Zeroizing::new(if compact {
            bob.encode_compact_secret().unwrap()
        } else {
            bob.encode_secret().unwrap()
        });
        let restored = Snapshot::decode_secret(&secret).unwrap();
        let received = evaluate_in_group(
            &restored,
            &[55; 16],
            Operation::ReceiveBound {
                binding: effective.clone(),
                wire: bytes.clone(),
            },
        )
        .unwrap();
        assert!(received.effective_binding.is_none());
        assert!(received.prepared.plaintext.as_deref() == Some(b"public dummy".as_slice()));
        assert!(
            encoded(&received.prepared.next).as_slice() == encoded(&legacy.next).as_slice(),
            "legacy composition differs"
        );
        assert!(received.prepared.expected_revision == legacy.expected_revision);
    }
}
#[test]
fn select_other_group_leaves_current_group_usable() {
    let (alice, bob) = pair();
    let (alice, bob) = add_group(alice, bob, 56);
    let sent = evaluate_in_group(
        &alice,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: b"group one".to_vec(),
        },
    )
    .unwrap();
    let binding = sent.effective_binding.unwrap();
    evaluate_in_group(
        &bob,
        &[55; 16],
        Operation::ReceiveBound {
            binding,
            wire: sent.prepared.wire.unwrap(),
        },
    )
    .unwrap();
    let other = evaluate_in_group(
        &sent.prepared.next,
        &[56; 16],
        Operation::SendBound {
            binding: route(56),
            body: b"group two".to_vec(),
        },
    )
    .unwrap();
    let received = evaluate_in_group(
        &bob,
        &[56; 16],
        Operation::ReceiveBound {
            binding: other.effective_binding.unwrap(),
            wire: other.prepared.wire.unwrap(),
        },
    )
    .unwrap();
    assert!(received.prepared.plaintext.as_deref() == Some(b"group two".as_slice()));
}
#[test]
fn bad_templates_pins_signer_and_disallowed_ops_fail_without_base_mutation() {
    let (alice, _) = pair();
    let before = encoded(&alice);
    let mut nonzero = route(55);
    nonzero.mls_epoch = 9;
    for binding in [nonzero, route(56)] {
        assert!(evaluate_in_group(
            &alice,
            &[55; 16],
            Operation::SendBound {
                binding,
                body: vec![1]
            }
        )
        .is_err());
    }
    let mut wrong_own = route(55);
    wrong_own.sender_credential = identity(3);
    let mut wrong_peer = route(55);
    wrong_peer.recipient_credential = identity(3);
    for binding in [wrong_own, wrong_peer] {
        assert!(evaluate_in_group(
            &alice,
            &[55; 16],
            Operation::SendBound {
                binding,
                body: vec![1]
            }
        )
        .is_err());
    }
    for op in [
        Operation::KeyPackage,
        Operation::SelectGroup(vec![55; 16]),
        Operation::Send(vec![1]),
        Operation::Receive(vec![1]),
    ] {
        assert!(matches!(
            evaluate_in_group(&alice, &[55; 16], op),
            Err(Error::UnsupportedControl)
        ));
    }
    assert!(evaluate_in_group(&alice, &[99; 16], Operation::Update).is_err());
    let mut missing = alice.clone();
    missing.kv.clear();
    assert!(matches!(
        evaluate_in_group(&missing, &[55; 16], Operation::Update),
        Err(Error::StateUnavailable)
    ));
    let mut bad_pin = alice.clone();
    Arc::make_mut(&mut bad_pin.known_groups)[0].peer_signature[0] ^= 1;
    assert!(evaluate_in_group(&bad_pin, &[55; 16], Operation::Update).is_err());
    assert!(
        encoded(&alice).as_slice() == before.as_slice(),
        "base changed on failure"
    );
}
#[test]
fn tamper_and_epoch_mismatch_reject_without_ratchet_consumption() {
    let (alice, bob) = pair();
    let sent = evaluate_in_group(
        &alice,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: b"public dummy".to_vec(),
        },
    )
    .unwrap();
    let binding = sent.effective_binding.unwrap();
    let wire = sent.prepared.wire.unwrap();
    let before = encoded(&bob);
    let mut damaged = wire.clone();
    let end = damaged.len() - 1;
    damaged[end] ^= 1;
    assert!(evaluate_in_group(
        &bob,
        &[55; 16],
        Operation::ReceiveBound {
            binding: binding.clone(),
            wire: damaged
        }
    )
    .is_err());
    let mut wrong = binding.clone();
    wrong.mls_epoch += 1;
    assert!(evaluate_in_group(
        &bob,
        &[55; 16],
        Operation::ReceiveBound {
            binding: wrong,
            wire: wire.clone()
        }
    )
    .is_err());
    assert!(
        encoded(&bob).as_slice() == before.as_slice(),
        "failed receive changed base"
    );
    evaluate_in_group(&bob, &[55; 16], Operation::ReceiveBound { binding, wire }).unwrap();
}
#[test]
fn pending_update_merge_clear_and_overflow_preserve_legacy_contract() {
    let (alice, bob) = pair();
    let update = evaluate_in_group(&alice, &[55; 16], Operation::Update).unwrap();
    let pending_before = encoded(&update.prepared.next);
    let pending_selected =
        evaluate(&update.prepared.next, Operation::SelectGroup(vec![55; 16])).unwrap();
    let mut legacy_binding = route(55);
    legacy_binding.mls_epoch = pending_selected.epoch.unwrap();
    let legacy_pending = evaluate(
        &pending_selected.next,
        Operation::SendBound {
            binding: legacy_binding,
            body: vec![1],
        },
    );
    let grouped_pending = evaluate_in_group(
        &update.prepared.next,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: vec![1],
        },
    );
    assert!(
        legacy_pending.is_ok() == grouped_pending.is_ok(),
        "pending permission changed"
    );
    if let (Ok(legacy), Ok(grouped)) = (legacy_pending, grouped_pending) {
        assert!(
            legacy.epoch == grouped.prepared.epoch
                && legacy.next.revision == grouped.prepared.next.revision
        );
    }
    let received = evaluate_in_group(
        &bob,
        &[55; 16],
        Operation::ReceiveControl(update.prepared.wire.unwrap()),
    )
    .unwrap();
    let merged = evaluate_in_group(
        &update.prepared.next,
        &[55; 16],
        Operation::MergeAcceptedCommit,
    )
    .unwrap();
    assert!(merged.prepared.epoch == received.prepared.epoch && merged.prepared.epoch == Some(2));
    let cleared = evaluate_in_group(
        &update.prepared.next,
        &[55; 16],
        Operation::ClearClosedCommit,
    )
    .unwrap();
    assert!(cleared.prepared.epoch == Some(1));
    assert!(
        encoded(&update.prepared.next).as_slice() == pending_before.as_slice(),
        "pending base changed"
    );
    for revision in [u64::MAX, u64::MAX - 1] {
        let mut state = alice.clone();
        state.revision = revision;
        let before = encoded(&state);
        assert!(evaluate_in_group(&state, &[55; 16], Operation::ClearClosedCommit).is_err());
        assert!(
            encoded(&state).as_slice() == before.as_slice(),
            "overflow changed base"
        );
    }
}

#[test]
fn selected_attachment_and_private_control_use_existing_inner_validators() {
    let (alice, bob) = pair();
    let manifest = AttachmentManifest {
        blob_id: vec![8; 16],
        representation_id: vec![9; 16],
        content_key: vec![10; 32],
        cipher_sha256: vec![11; 32],
        plaintext_length: 3,
        file_name: "dummy.png".into(),
        mime_type: "image/png".into(),
        width: 1,
        height: 1,
        duration_ms: 0,
        format_version: 1,
        thumbnail: None,
    };
    let mut binding = route(55);
    binding.blob_ids = vec![manifest.blob_id.clone()];
    let sent = evaluate_in_group(
        &alice,
        &[55; 16],
        Operation::SendBoundAttachments {
            binding: binding.clone(),
            body: vec![],
            attachments: vec![manifest.clone()],
        },
    )
    .unwrap();
    let received = evaluate_in_group(
        &bob,
        &[55; 16],
        Operation::ReceiveBound {
            binding: sent.effective_binding.unwrap(),
            wire: sent.prepared.wire.unwrap(),
        },
    )
    .unwrap();
    assert!(
        received.prepared.attachments.as_deref() == Some([manifest.clone()].as_slice()),
        "manifest changed"
    );
    let mut bad = manifest;
    bad.file_name = "../bad".into();
    assert!(evaluate_in_group(
        &alice,
        &[55; 16],
        Operation::SendBoundAttachments {
            binding,
            body: vec![],
            attachments: vec![bad],
        }
    )
    .is_err());
    for kind in 1..=5 {
        let control = MessageControl {
            version: 1,
            kind,
            target_logical_id: vec![7; 16],
            revision: 1,
            emoji: if matches!(kind, 3 | 4) {
                "👍".into()
            } else {
                String::new()
            },
        };
        let mut binding = route(55);
        binding.delivery_class = control.delivery_class();
        let body = if kind <= 2 {
            b"edited public dummy".to_vec()
        } else {
            vec![]
        };
        let sent = evaluate_in_group(
            &alice,
            &[55; 16],
            Operation::SendBoundControl {
                binding,
                body: body.clone(),
                attachments: vec![],
                control: control.clone(),
            },
        )
        .unwrap();
        let received = evaluate_in_group(
            &bob,
            &[55; 16],
            Operation::ReceiveBound {
                binding: sent.effective_binding.unwrap(),
                wire: sent.prepared.wire.unwrap(),
            },
        )
        .unwrap();
        assert!(received.prepared.control.as_ref() == Some(&control));
        assert!(received.prepared.plaintext == Some(body));
    }
}

#[test]
fn exporter_matches_between_members_and_is_bound_to_label_context_and_epoch() {
    let (alice, bob) = pair();
    let label = "Chrono test exporter v1";
    let (a1, alice_epoch) =
        export_secret_in_group(&alice, &[55; 16], label, b"call-1", 32).unwrap();
    let (b1, bob_epoch) = export_secret_in_group(&bob, &[55; 16], label, b"call-1", 32).unwrap();
    assert!(a1 == b1, "both members derive the same secret");
    assert!(alice_epoch == bob_epoch && alice_epoch == 1);
    assert!(a1.len() == 32);
    let (other_context, _) =
        export_secret_in_group(&alice, &[55; 16], label, b"call-2", 32).unwrap();
    let (other_label, _) =
        export_secret_in_group(&alice, &[55; 16], "Chrono test exporter v2", b"call-1", 32)
            .unwrap();
    assert!(other_context != a1 && other_label != a1);
    // Read-only: exporting twice gives the same value and never changes the state.
    let before = encoded(&alice);
    let (again, _) = export_secret_in_group(&alice, &[55; 16], label, b"call-1", 32).unwrap();
    assert!(again == a1 && *encoded(&alice) == *before);

    // An unresolved own Commit makes the epoch ambiguous.
    let update = evaluate_in_group(&alice, &[55; 16], Operation::Update).unwrap();
    assert!(matches!(
        export_secret_in_group(&update.prepared.next, &[55; 16], label, b"call-1", 32),
        Err(Error::UnsupportedControl)
    ));
    // After both members process the Commit, both derive a new, matching epoch secret.
    let wire = update.prepared.wire.clone().unwrap();
    let alice2 = evaluate_in_group(
        &update.prepared.next,
        &[55; 16],
        Operation::MergeAcceptedCommit,
    )
    .unwrap()
    .prepared
    .next;
    let bob2 = evaluate_in_group(&bob, &[55; 16], Operation::ReceiveControl(wire))
        .unwrap()
        .prepared
        .next;
    let (a2, alice_epoch2) =
        export_secret_in_group(&alice2, &[55; 16], label, b"call-1", 32).unwrap();
    let (b2, bob_epoch2) = export_secret_in_group(&bob2, &[55; 16], label, b"call-1", 32).unwrap();
    assert!(a2 == b2 && alice_epoch2 == 2 && bob_epoch2 == 2);
    assert!(a2 != a1, "a new epoch exports a new secret");
}

#[test]
fn exporter_rejects_out_of_range_inputs_and_unknown_groups() {
    let (alice, _) = pair();
    let ok = "Chrono test exporter v1";
    for (label, context, length) in [
        ("", b"c".to_vec(), 32),
        (&"x".repeat(65)[..], b"c".to_vec(), 32),
        ("caf\u{e9}", b"c".to_vec(), 32),
        ("tab\tlabel", b"c".to_vec(), 32),
        (ok, vec![0; 257], 32),
        (ok, b"c".to_vec(), 15),
        (ok, b"c".to_vec(), 65),
    ] {
        assert!(matches!(
            export_secret_in_group(&alice, &[55; 16], label, &context, length),
            Err(Error::InvalidInput)
        ));
    }
    assert!(export_secret_in_group(&alice, &[55; 16], &"x".repeat(64), &[0; 256], 64).is_ok());
    assert!(export_secret_in_group(&alice, &[55; 16], ok, b"", 16).is_ok());
    assert!(matches!(
        export_secret_in_group(&alice, &[66; 16], ok, b"c", 32),
        Err(Error::StateUnavailable)
    ));
}

/// A retired pairwise group no longer exports call keys; the other group still does.
#[test]
fn exporter_refuses_a_retired_group() {
    let (alice, bob) = pair();
    let (alice, _bob) = add_group(alice, bob, 56);
    let label = "Chrono test exporter v1";
    assert!(export_secret_in_group(&alice, &[56; 16], label, b"call", 32).is_ok());
    let retired = alice
        .retire_group(&GroupRetirementRequest {
            group_id: vec![56; 16],
            replacement_group_id: vec![55; 16],
            expected_epoch: 1,
        })
        .unwrap();
    assert!(matches!(
        export_secret_in_group(&retired, &[56; 16], label, b"call", 32),
        Err(Error::StateUnavailable)
    ));
    let decoded = Snapshot::decode_secret(&encoded(&retired)).unwrap();
    assert!(matches!(
        export_secret_in_group(&decoded, &[56; 16], label, b"call", 32),
        Err(Error::StateUnavailable)
    ));
    assert!(export_secret_in_group(&retired, &[55; 16], label, b"call", 32).is_ok());
}
