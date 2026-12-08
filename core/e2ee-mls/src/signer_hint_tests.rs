/*
 * chrono-protocol
 * signer_hint_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Public dummy traffic; never format keys, signatures or encoded snapshots.
use super::selected_group_tests::{encoded, pair, route};
use super::*;
fn hits() -> usize {
    signer_hint::HITS.with(|n| n.get())
}
fn send(state: &Snapshot, body: &[u8]) -> GroupPrepared {
    evaluate_in_group(
        state,
        &[55; 16],
        Operation::SendBound {
            binding: route(55),
            body: body.to_vec(),
        },
    )
    .unwrap()
}
fn reload(state: &Snapshot) -> Snapshot {
    Snapshot::decode_secret(&encoded(state)).unwrap()
}
#[test]
fn consecutive_send_reuses_valid_key_and_serialization_remains_cold() {
    let (a, _) = pair();
    let a = reload(&a);
    assert!(a.signer_hint.lock().unwrap().is_none());
    let before = encoded(&a);
    let h = hits();
    let first = send(&a, b"public one");
    assert!(hits() == h);
    assert!(first.prepared.next.signer_hint.lock().unwrap().is_some());
    let second = send(&first.prepared.next, b"public two");
    assert!(hits() == h + 1);
    assert!(!Arc::ptr_eq(
        &first.prepared.next.signer_hint,
        &second.prepared.next.signer_hint
    ));
    assert!(encoded(&a).as_slice() == before.as_slice());
    let restored = reload(&second.prepared.next);
    assert!(restored.signer_hint.lock().unwrap().is_none());
    let h = hits();
    send(&restored, b"stateless cold");
    assert!(hits() == h);
    let bytes = encoded(&second.prepared.next);
    let mut object: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    object["signer_hint"] = true.into();
    assert!(Snapshot::decode_secret(&serde_json::to_vec(&object).unwrap()).is_err());
}
#[test]
fn bidirectional_alternation_derives_each_owner_first_then_carries_without_skipping_verification() {
    let (a, b) = pair();
    let mut a = reload(&a);
    let mut b = reload(&b);
    let cold = signer_hint::COLD_SIGNERS.with(|n| n.get());
    let signed = signer_hint::SIGNING_HITS.with(|n| n.get());
    let carried = signer_hint::CARRIES.with(|n| n.get());
    for _ in 0..3 {
        let outgoing = send(&a, b"public alternating");
        let incoming = evaluate_in_group(
            &b,
            &[55; 16],
            Operation::ReceiveBound {
                binding: outgoing.effective_binding.unwrap(),
                wire: outgoing.prepared.wire.unwrap(),
            },
        )
        .unwrap();
        // First incoming receives without preparation; later receives carry only
        // an already validated key and still authenticate every wire.

        // Reverse routing for the peer response; all cryptographic checks remain.
        let mut binding = route(55);
        std::mem::swap(
            &mut binding.sender_credential,
            &mut binding.recipient_credential,
        );
        let reply = evaluate_in_group(
            &incoming.prepared.next,
            &[55; 16],
            Operation::SendBound {
                binding,
                body: b"public reply".to_vec(),
            },
        )
        .unwrap();
        let received = evaluate_in_group(
            &outgoing.prepared.next,
            &[55; 16],
            Operation::ReceiveBound {
                binding: reply.effective_binding.unwrap(),
                wire: reply.prepared.wire.unwrap(),
            },
        )
        .unwrap();
        assert!(received.prepared.next.signer_hint.lock().unwrap().is_some());
        a = received.prepared.next;
        b = reply.prepared.next;
    }
    assert!(signer_hint::COLD_SIGNERS.with(|n| n.get()) - cold == 2);
    assert!(signer_hint::SIGNING_HITS.with(|n| n.get()) - signed == 4);
    assert!(signer_hint::CARRIES.with(|n| n.get()) - carried == 5);
    println!("sdk24_alternating messages=6 verified_receives=6 cold_lazy_signers=2 reused_signers=4 dormant_carries=5");
}
#[test]
fn map_metadata_row_change_and_poison_never_authorize_a_cached_key() {
    for kind in 0..4 {
        let (a, _) = pair();
        let mut warm = send(&reload(&a), b"warm").prepared.next;
        let source = read_operation_signer(&warm, &warm.provider().unwrap()).unwrap();
        match kind {
            0 => {
                warm.kv
                    .insert(b"unused dummy".to_vec(), b"[]".to_vec().into());
            }
            1 => {
                warm.identity[0] ^= 1;
            }
            2 => {
                // Equal serialized source bytes but a new immutable row must miss.
                let row = signer_hint::SignerRow::read(&warm, &source).unwrap();
                // Re-store via authoritative provider, replacing row ownership.
                let provider = warm.provider().unwrap();
                source.store(provider.storage()).unwrap();
                warm.kv = export(provider).unwrap();
                drop(row);
            }
            _ => {
                let slot = warm.signer_hint.clone();
                let _ = std::panic::catch_unwind(|| {
                    let _guard = slot.lock().unwrap();
                    panic!("public dummy poison");
                });
            }
        }
        let provider = warm.provider().unwrap();
        let h = hits();
        assert!(warm.take_signer_hint(&provider, &source).unwrap().is_none());
        // Metadata corruption must not hit; safe source still signs through old derive.
        source.operation_signer().sign(b"public fallback").unwrap();
        assert!(hits() == h);
    }
}
#[test]
fn failed_send_drops_consumed_key_and_clone_race_takes_at_most_once() {
    let (a, _) = pair();
    let warm = send(&reload(&a), b"warm").prepared.next;
    let before = encoded(&warm);
    let mut bad = route(55);
    bad.sender_credential[0] ^= 1;
    let h = hits();
    assert!(evaluate_in_group(
        &warm,
        &[55; 16],
        Operation::SendBound {
            binding: bad,
            body: b"bad".to_vec()
        }
    )
    .is_err());
    assert!(hits() == h + 1 && warm.signer_hint.lock().unwrap().is_none());
    assert!(encoded(&warm).as_slice() == before.as_slice());
    let warm = send(&warm, b"warm again").prepared.next;
    let clones = [warm.clone(), warm.clone()];
    let barrier = Arc::new(std::sync::Barrier::new(2));
    let jobs = clones
        .into_iter()
        .map(|state| {
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                let h = hits();
                send(&state, b"parallel public");
                hits() - h
            })
        })
        .collect::<Vec<_>>();
    assert!(jobs.into_iter().map(|j| j.join().unwrap()).sum::<usize>() == 1);
}
#[test]
fn actual_provider_mutation_misses_while_no_signing_only_carries_existing_valid_key() {
    let (a, _) = pair();
    let warm = send(&reload(&a), b"warm").prepared.next;
    let provider = warm.provider().unwrap();
    let source = read_operation_signer(&warm, &provider).unwrap();
    provider.storage().values.write().unwrap().clear();
    let h = hits();
    assert!(warm.take_signer_hint(&provider, &source).unwrap().is_none());
    assert!(hits() == h);
    let warm = send(&warm, b"warm again").prepared.next;
    let next = evaluate(&warm, Operation::SelectGroup(vec![55; 16]))
        .unwrap()
        .next;
    assert!(next.signer_hint.lock().unwrap().is_some());
    assert!(warm.signer_hint.lock().unwrap().is_none());
    let cold = reload(&next);
    let coldnext = evaluate(&cold, Operation::SelectGroup(vec![55; 16]))
        .unwrap()
        .next;
    assert!(coldnext.signer_hint.lock().unwrap().is_none());
}
#[test]
fn tampered_receive_discards_dormant_key_and_good_retry_authenticates_from_original_state() {
    let (a, b) = pair();
    let a = reload(&a);
    let b = reload(&b);
    let mut reverse = route(55);
    std::mem::swap(
        &mut reverse.sender_credential,
        &mut reverse.recipient_credential,
    );
    let warm = evaluate_in_group(
        &b,
        &[55; 16],
        Operation::SendBound {
            binding: reverse,
            body: b"public peer warm".to_vec(),
        },
    )
    .unwrap()
    .prepared
    .next;
    let outgoing = send(&a, b"public authenticated");
    let binding = outgoing.effective_binding.unwrap();
    let wire = outgoing.prepared.wire.unwrap();
    let before = encoded(&warm);
    let mut damaged = wire.clone();
    let last = damaged.len() - 1;
    damaged[last] ^= 1;
    assert!(evaluate_in_group(
        &warm,
        &[55; 16],
        Operation::ReceiveBound {
            binding: binding.clone(),
            wire: damaged
        }
    )
    .is_err());
    assert!(warm.signer_hint.lock().unwrap().is_none());
    assert!(encoded(&warm).as_slice() == before.as_slice());
    let result = evaluate_in_group(
        &warm,
        &[55; 16],
        Operation::ReceiveBound {
            binding: binding.clone(),
            wire: wire.clone(),
        },
    )
    .unwrap()
    .prepared;
    assert!(result.plaintext.as_deref() == Some(b"public authenticated".as_slice()));
    assert!(result.next.signer_hint.lock().unwrap().is_none());
    assert!(evaluate_in_group(
        &result.next,
        &[55; 16],
        Operation::ReceiveBound { binding, wire }
    )
    .is_err());
}
#[test]
fn warm_hint_never_signs_a_changed_seed_with_the_old_public_key() {
    let (a, _) = pair();
    let warm = send(&reload(&a), b"warm source").prepared.next;
    let mut damaged = warm.clone();
    let (key, mut source) = damaged
        .kv
        .iter()
        .find_map(|(key, bytes)| {
            let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
            (value.get("private").is_some() && value.get("signature_scheme").is_some())
                .then(|| (key.clone(), value))
        })
        .unwrap();
    let old = source["private"][0].as_u64().unwrap();
    source["private"][0] = ((old + 1) % 256).into();
    damaged
        .kv
        .insert(key, serde_json::to_vec(&source).unwrap().into());
    let before = encoded(&damaged);
    assert!(matches!(
        evaluate_in_group(
            &damaged,
            &[55; 16],
            Operation::SendBound {
                binding: route(55),
                body: b"must reject".to_vec()
            }
        ),
        Err(Error::CryptoRejected)
    ));
    assert!(encoded(&damaged).as_slice() == before.as_slice());
    send(&warm, b"original retry remains valid");
}
#[test]
fn retired_and_discarded_successors_have_no_secret_signer_hint() {
    use super::selected_group_tests::add_group;
    let (a, b) = pair();
    let (a, b) = add_group(a, b, 56);
    let warm = send(&a, b"warm before retire").prepared.next;
    let retired = warm
        .retire_group(&GroupRetirementRequest {
            group_id: vec![55; 16],
            replacement_group_id: vec![56; 16],
            expected_epoch: 1,
        })
        .unwrap();
    assert!(retired.signer_hint.lock().unwrap().is_none());
    assert!(
        warm.signer_hint.lock().unwrap().is_some(),
        "caller still owns original Snapshot"
    );
    let package = evaluate(&b, Operation::KeyPackage).unwrap();
    let open = evaluate_pinned(
        &retired,
        Operation::Open {
            group_id: vec![57; 16],
            peer_identity: b.public_identity().0.to_vec(),
            key_package: package.wire.unwrap(),
        },
        b.public_identity().1,
    )
    .unwrap()
    .next;
    assert!(open.signer_hint.lock().unwrap().is_some());
    let discarded = open
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![57; 16],
            expected_revision: open.revision,
        })
        .unwrap();
    assert!(discarded.signer_hint.lock().unwrap().is_none());
}
