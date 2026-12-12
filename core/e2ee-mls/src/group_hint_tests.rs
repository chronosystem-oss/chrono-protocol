/*
 * chrono-protocol
 * group_hint_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Cache is optional. Dynamic dummy secrets never enter assertion formatting.
use super::selected_group_tests::{add_group, encoded, pair, route};
use super::*;
use zeroize::Zeroizing;
fn no_hint(state: &Snapshot) -> Snapshot {
    let mut next = state.clone();
    next.group_hint = group_hint::empty();
    next
}
fn loads() -> usize {
    group_hint::LOADS.with(|n| n.get())
}
fn hits() -> usize {
    group_hint::HITS.with(|n| n.get())
}
fn send(state: &Snapshot, id: u8, body: &[u8]) -> GroupPrepared {
    evaluate_in_group(
        state,
        &[id; 16],
        Operation::SendBound {
            binding: route(id),
            body: body.to_vec(),
        },
    )
    .unwrap()
}
fn receive(state: &Snapshot, binding: RoutingBinding, wire: Vec<u8>) -> Prepared {
    evaluate_in_group(
        state,
        &binding.group_id.clone(),
        Operation::ReceiveBound { binding, wire },
    )
    .unwrap()
    .prepared
}
#[test]
fn validated_decode_and_success_next_reuse_group_without_operation_load() {
    let (alice, _) = pair();
    let bytes = encoded(&alice);
    let l = loads();
    let decoded = Snapshot::decode_secret(&bytes).unwrap();
    assert!(loads() == l + 1);
    let l = loads();
    let h = hits();
    let sent = send(&decoded, 55, b"public dummy");
    assert!(loads() == l && hits() == h + 1);
    let next = send(&sent.prepared.next, 55, b"next dummy");
    assert!(loads() == l && hits() == h + 2);
    assert!(!Arc::ptr_eq(
        &decoded.group_hint,
        &next.prepared.next.group_hint
    ));
    let before = encoded(&next.prepared.next);
    assert!(
        before.as_slice() == encoded(&no_hint(&next.prepared.next)).as_slice(),
        "hint serialized"
    );
    assert!(before.len() == next.prepared.next.encoded_size().unwrap());
    // Read-only access deliberately still loads authoritative state.
    let l = loads();
    next.prepared.next.epoch().unwrap();
    assert!(loads() == l + 1);
}
#[test]
fn clone_parallel_take_once_is_send_sync_and_preserves_canonical_base() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Snapshot>();
    send_sync::<MlsGroup>();
    send_sync::<group_hint::GroupHint>();
    let (alice, _) = pair();
    let base = Snapshot::decode_secret(&encoded(&alice)).unwrap();
    let before = encoded(&base);
    let a = base.clone();
    let b = base.clone();
    let barrier = Arc::new(std::sync::Barrier::new(2));
    let handles = [a, b]
        .into_iter()
        .map(|state| {
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                let l = loads();
                let h = hits();
                let result = send(&state, 55, b"parallel dummy");
                assert!(result.prepared.next.revision == state.revision + 2);
                (loads() - l, hits() - h)
            })
        })
        .collect::<Vec<_>>();
    let totals = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    assert!(totals == (1, 1));
    assert!(
        encoded(&base).as_slice() == before.as_slice(),
        "parallel mutated base"
    );
}
#[test]
fn changed_map_metadata_group_and_poison_use_authoritative_fallback() {
    let (alice, bob) = pair();
    let (alice, _) = add_group(alice, bob, 56);
    for kind in 0..4 {
        let mut state = Snapshot::decode_secret(&encoded(&alice)).unwrap();
        match kind {
            0 => {
                state
                    .kv
                    .insert(b"unused-dummy-key".to_vec(), b"[]".to_vec().into());
            }
            1 => {
                state.identity[0] ^= 1;
            }
            2 => {
                state.group_id = Some(vec![55; 16]);
                let pin = state
                    .known_groups
                    .iter()
                    .find(|p| p.group_id == vec![55; 16])
                    .unwrap();
                state.peer_identity = Some(pin.peer_identity.clone());
                state.peer_signature = Some(pin.peer_signature.clone());
            }
            _ => {
                let slot = state.group_hint.clone();
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _guard = slot.lock().unwrap();
                    panic!("public dummy poison")
                }));
            }
        }
        let id = if kind == 2 { 55 } else { 56 };
        let clean = no_hint(&state);
        let l = loads();
        let h = hits();
        let result = evaluate_in_group(&state, &[id; 16], Operation::ClearClosedCommit);
        let legacy = evaluate_in_group(&clean, &[id; 16], Operation::ClearClosedCommit);
        assert!(loads() == l + 2 && hits() == h, "stale hint used");
        match (result, legacy) {
            (Ok(a), Ok(b)) => assert!(
                encoded(&a.prepared.next).as_slice() == encoded(&b.prepared.next).as_slice(),
                "fallback differed"
            ),
            (Err(a), Err(b)) => assert!(a == b),
            _ => panic!("cache changed permission"),
        }
    }
}
#[test]
fn failed_receive_drops_hint_and_retry_falls_back_without_ratchet_consumption() {
    let (alice, bob) = pair();
    let bob = Snapshot::decode_secret(&encoded(&bob)).unwrap();
    let before = encoded(&bob);
    let sent = send(&alice, 55, b"public retry dummy");
    let binding = sent.effective_binding.unwrap();
    let wire = sent.prepared.wire.unwrap();
    let mut bad = wire.clone();
    let end = bad.len() - 1;
    bad[end] ^= 1;
    let h = hits();
    assert!(evaluate_in_group(
        &bob,
        &[55; 16],
        Operation::ReceiveBound {
            binding: binding.clone(),
            wire: bad
        }
    )
    .is_err());
    assert!(hits() == h + 1);
    assert!(
        encoded(&bob).as_slice() == before.as_slice(),
        "failure mutated base"
    );
    let l = loads();
    receive(&bob, binding, wire);
    assert!(loads() == l + 1);
}
#[test]
fn unknown_hint_input_is_rejected_and_keypackage_next_has_fresh_empty_slot() {
    let (alice, _) = pair();
    let bytes = encoded(&alice);
    let state = Snapshot::decode_secret(&bytes).unwrap();
    let mut object: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    object["group_hint"] = serde_json::json!({"epoch":9});
    let bad = Zeroizing::new(serde_json::to_vec(&object).unwrap());
    assert!(Snapshot::decode_secret(&bad).is_err());
    let packed = Zeroizing::new(alice.encode_compact_secret().unwrap());
    let length = u32::from_be_bytes(packed[12..16].try_into().unwrap()) as usize;
    let mut metadata: serde_json::Value = serde_json::from_slice(&packed[20..20 + length]).unwrap();
    metadata["group_hint"] = serde_json::json!({"epoch":9});
    let metadata = Zeroizing::new(serde_json::to_vec(&metadata).unwrap());
    let mut injected = Zeroizing::new(packed[..20].to_vec());
    injected[12..16].copy_from_slice(&(metadata.len() as u32).to_be_bytes());
    injected.extend_from_slice(&metadata);
    injected.extend_from_slice(&packed[20 + length..]);
    assert!(Snapshot::decode_secret(&injected).is_err());

    let next = evaluate(&state, Operation::KeyPackage).unwrap().next;
    assert!(!Arc::ptr_eq(&next.group_hint, &state.group_hint));
    assert!(next.group_hint.lock().unwrap().is_none());
    assert!(state.group_hint.lock().unwrap().is_some());
}
#[test]
fn out_of_order_receive_replay_control_merge_clear_match_no_hint() {
    let (alice, bob) = pair();
    let first = send(&alice, 55, b"first dummy");
    let second = send(&first.prepared.next, 55, b"second dummy");
    let one = (
        first.effective_binding.unwrap(),
        first.prepared.wire.unwrap(),
    );
    let two = (
        second.effective_binding.unwrap(),
        second.prepared.wire.unwrap(),
    );
    let mut cached = Snapshot::decode_secret(&encoded(&bob)).unwrap();
    let mut uncached = no_hint(&bob);
    for (binding, wire) in [two.clone(), one.clone()] {
        cached = receive(&cached, binding.clone(), wire.clone()).next;
        uncached = receive(&no_hint(&uncached), binding, wire).next;
        assert!(
            encoded(&cached).as_slice() == encoded(&uncached).as_slice(),
            "out-of-order differs"
        );
    }
    assert!(evaluate_in_group(
        &cached,
        &[55; 16],
        Operation::ReceiveBound {
            binding: one.0,
            wire: one.1
        }
    )
    .is_err());
    assert!(
        encoded(&cached).as_slice() == encoded(&uncached).as_slice(),
        "replay modified canonical base"
    );
    let update = evaluate_in_group(&second.prepared.next, &[55; 16], Operation::Update)
        .unwrap()
        .prepared;
    let cached = Snapshot::decode_secret(&encoded(&cached)).unwrap();
    let clock_before = std::time::SystemTime::now();
    let a = evaluate_in_group(
        &cached,
        &[55; 16],
        Operation::ReceiveControl(update.wire.clone().unwrap()),
    )
    .unwrap()
    .prepared;
    let b = evaluate_in_group(
        &no_hint(&uncached),
        &[55; 16],
        Operation::ReceiveControl(update.wire.clone().unwrap()),
    )
    .unwrap()
    .prepared;
    // Independent commit merges record distinct wall-clock added_at values.
    // Compare every other persisted field, not a broad secret-state exception.
    assert_same_except_commit_clock(&a.next, &b.next);
    // Baseline reload-vs-reload has the same upstream clock-only nondeterminism.
    let baseline = evaluate_in_group(
        &no_hint(&uncached),
        &[55; 16],
        Operation::ReceiveControl(update.wire.clone().unwrap()),
    )
    .unwrap()
    .prepared;
    assert_same_except_commit_clock(&b.next, &baseline.next);
    let clock_after = std::time::SystemTime::now();
    for state in [&a.next, &b.next, &baseline.next] {
        assert_commit_clock_between(state, clock_before, clock_after);
    }

    let merged = evaluate_in_group(&update.next, &[55; 16], Operation::MergeAcceptedCommit)
        .unwrap()
        .prepared;
    let sent = send(&merged.next, 55, b"post-commit dummy");
    let binding = sent.effective_binding.unwrap();
    let wire = sent.prepared.wire.unwrap();
    let received = receive(&a.next, binding.clone(), wire.clone());
    let reloaded = receive(&no_hint(&b.next), binding, wire);
    assert!(received.plaintext.as_deref() == Some(b"post-commit dummy".as_slice()));
    assert_same_except_commit_clock(&received.next, &reloaded.next);
    for merge in [false, true] {
        let op = || {
            if merge {
                Operation::MergeAcceptedCommit
            } else {
                Operation::ClearClosedCommit
            }
        };
        let a = evaluate_in_group(&update.next, &[55; 16], op())
            .unwrap()
            .prepared;
        let b = evaluate_in_group(&no_hint(&update.next), &[55; 16], op())
            .unwrap()
            .prepared;
        assert_same_except_commit_clock(&a.next, &b.next);
    }
}

fn assert_same_except_commit_clock(a: &Snapshot, b: &Snapshot) {
    let mut am = a.clone();
    let mut bm = b.clone();
    am.kv = SharedMap::default();
    bm.kv = SharedMap::default();
    assert!(
        encoded(&am).as_slice() == encoded(&bm).as_slice(),
        "snapshot metadata differs"
    );
    assert!(a.kv.len() == b.kv.len());
    for (key, value) in a.kv.iter() {
        let other = b.kv.get(key).expect("matching storage key");
        if value == other {
            continue;
        }
        // The past-epoch record stores when each epoch became past, in UNIX seconds: the two
        // evaluations may straddle a second boundary, so only the epochs must match and the times be close.
        if key.starts_with(b"SafeTapPastEpochs") {
            let entries = |v: &[u8]| -> Vec<(u64, u64)> {
                v.chunks(16)
                    .map(|c| {
                        (
                            u64::from_be_bytes(c[..8].try_into().unwrap()),
                            u64::from_be_bytes(c[8..].try_into().unwrap()),
                        )
                    })
                    .collect()
            };
            let (ae, be) = (entries(value), entries(other));
            assert!(
                ae.len() == be.len()
                    && ae
                        .iter()
                        .zip(&be)
                        .all(|(x, y)| x.0 == y.0 && x.1.abs_diff(y.1) <= 2),
                "past-epoch record differs"
            );
            continue;
        }
        assert!(
            key.starts_with(b"MessageSecrets"),
            "non-clock record differs"
        );
        let mut av: serde_json::Value = serde_json::from_slice(value).unwrap();
        let mut bv: serde_json::Value = serde_json::from_slice(other).unwrap();
        for v in [&mut av, &mut bv] {
            let clock = v
                .get_mut("message_secrets")
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove("added_at");
            assert!(clock.is_some(), "expected upstream commit clock missing");
        }
        assert!(av == bv, "non-clock group state differs");
    }
}

fn assert_commit_clock_between(
    state: &Snapshot,
    before: std::time::SystemTime,
    after: std::time::SystemTime,
) {
    let mut found = false;
    for (key, value) in state.kv.iter() {
        if !key.starts_with(b"MessageSecrets") {
            continue;
        }
        let record: serde_json::Value = serde_json::from_slice(value).unwrap();
        let clock = record
            .get("message_secrets")
            .unwrap()
            .get("added_at")
            .unwrap();
        let actual: std::time::SystemTime = serde_json::from_value(clock.clone()).unwrap();
        assert!(
            actual >= before && actual <= after,
            "new epoch clock outside operation window"
        );
        found = true;
    }
    assert!(found, "new epoch clock missing");
}

#[test]
fn retirement_and_closed_open_next_do_not_retain_deleted_group_hint() {
    let (alice, bob) = pair();
    let (alice, bob) = add_group(alice, bob, 56);
    let alice = Snapshot::decode_secret(&encoded(&alice)).unwrap();
    assert!(alice.group_hint.lock().unwrap().is_some());
    let retired = alice
        .retire_group(&GroupRetirementRequest {
            group_id: vec![56; 16],
            replacement_group_id: vec![55; 16],
            expected_epoch: 1,
        })
        .unwrap();
    assert!(retired.group_hint.lock().unwrap().is_none());
    assert!(!Arc::ptr_eq(&retired.group_hint, &alice.group_hint));
    assert!(alice.group_hint.lock().unwrap().is_some());
    let package = evaluate(&bob, Operation::KeyPackage).unwrap();
    let open = evaluate_pinned(
        &retired,
        Operation::Open {
            group_id: vec![57; 16],
            peer_identity: bob.public_identity().0.to_vec(),
            key_package: package.wire.unwrap(),
        },
        bob.public_identity().1,
    )
    .unwrap()
    .next;
    let pending = Snapshot::decode_secret(&encoded(&open)).unwrap();
    assert!(pending.group_hint.lock().unwrap().is_some());
    let discarded = pending
        .discard_unopened_group(&UnopenedGroupDiscardRequest {
            group_id: vec![57; 16],
            expected_revision: pending.revision,
        })
        .unwrap();
    assert!(discarded.group_hint.lock().unwrap().is_none());
    assert!(!Arc::ptr_eq(&discarded.group_hint, &pending.group_hint));
    assert!(pending.group_hint.lock().unwrap().is_some());
}

#[test]
fn provider_only_mutation_or_poison_never_bypasses_authoritative_storage() {
    let (alice, _) = pair();
    let state = Snapshot::decode_secret(&encoded(&alice)).unwrap();
    let provider = state.provider().unwrap();
    provider.storage().values.write().unwrap().clear();
    let h = hits();
    let l = loads();
    assert!(matches!(
        state.group_for_operation(&provider),
        Err(Error::StateUnavailable)
    ));
    assert!(
        hits() == h && loads() == l + 1,
        "mutated provider used stale hint"
    );
    let state = Snapshot::decode_secret(&encoded(&alice)).unwrap();
    let provider = state.provider().unwrap();
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = provider.storage().values.write().unwrap();
        panic!("public dummy provider poison");
    }));
    let h = hits();
    let l = loads();
    assert!(matches!(
        state.group_for_operation(&provider),
        Err(Error::StateUnavailable)
    ));
    assert!(
        hits() == h && loads() == l,
        "poisoned provider reached upstream unwrap"
    );
}
