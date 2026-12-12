/*
 * chrono-protocol
 * value_format_tests.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/12.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */
//! Stored OpenMLS entity values: binary form after a write, legacy JSON still read.

use super::stored_value_view;
use super::*;
use openmls_memory_storage::SharedMap;

const BINARY_MAGIC: [u8; 2] = [0xB5, 0x01];
/// List values (element bytes are compared on removal) stay JSON.
const LIST_LABELS: [&[u8]; 2] = [b"OwnLeafNodes", b"ProposalQueueRefs"];
/// Own SafeTap records that are not serde entities.
const OWN_LABELS: [&[u8]; 1] = [b"SafeTapPastEpochs"];

fn label_is(key: &[u8], labels: &[&[u8]]) -> bool {
    labels.iter().any(|label| key.starts_with(label))
}

/// Alice (identity 1) sends in the selected test group 55.
fn send(from: &Snapshot, body: &[u8]) -> (Snapshot, Vec<u8>, RoutingBinding) {
    let sent = evaluate_in_group(
        from,
        &[55; 16],
        Operation::SendBound {
            binding: super::selected_group_tests::route(55),
            body: body.to_vec(),
        },
    )
    .unwrap();
    let binding = sent.effective_binding.clone().unwrap();
    (sent.prepared.next, sent.prepared.wire.unwrap(), binding)
}

fn receive(to: &Snapshot, wire: Vec<u8>, binding: RoutingBinding, body: &[u8]) -> Snapshot {
    let got = evaluate_in_group(to, &[55; 16], Operation::ReceiveBound { binding, wire }).unwrap();
    assert!(got.prepared.plaintext.as_deref() == Some(body));
    got.prepared.next
}

fn reload(state: &Snapshot) -> Snapshot {
    Snapshot::decode_secret(&state.encode_compact_secret().unwrap()).unwrap()
}

/// The same state with every binary entity value rewritten as legacy JSON.
fn as_legacy_json(state: &Snapshot) -> Snapshot {
    let mut converted = 0;
    let entries: Vec<(Vec<u8>, Vec<u8>)> = state
        .kv
        .iter()
        .map(|(key, value)| {
            let bytes = if value.starts_with(&BINARY_MAGIC) {
                converted += 1;
                serde_json::to_vec(&stored_value_view::json(value)).unwrap()
            } else {
                value.to_vec()
            };
            (key.clone(), bytes)
        })
        .collect();
    assert!(converted >= 5, "expected binary entity values to convert");
    let mut legacy = state.clone();
    legacy.kv = SharedMap::try_from_iter(entries).unwrap();
    reload(&legacy)
}

fn assert_entity_values_binary(state: &Snapshot) {
    let mut binary = 0;
    for (key, value) in state.kv.iter() {
        if label_is(key, &LIST_LABELS) || label_is(key, &OWN_LABELS) {
            assert!(
                !value.starts_with(&BINARY_MAGIC),
                "list/own value became binary"
            );
            continue;
        }
        assert!(
            value.starts_with(&BINARY_MAGIC),
            "entity value not binary: {}",
            String::from_utf8_lossy(&key[..key.len().min(24)])
        );
        binary += 1;
    }
    assert!(binary >= 5);
}

#[test]
fn entity_values_are_binary_after_writes_and_survive_reload() {
    let (alice, bob) = super::selected_group_tests::pair();
    let (alice, bob) = (reload(&alice), reload(&bob));
    assert_entity_values_binary(&alice);
    assert_entity_values_binary(&bob);
    let (alice, wire, binding) = send(&alice, b"public dummy one");
    let bob = receive(&reload(&bob), wire, binding, b"public dummy one");
    let (alice, wire, binding) = send(&reload(&alice), b"public dummy two");
    let bob = receive(&reload(&bob), wire, binding, b"public dummy two");
    assert_entity_values_binary(&reload(&alice));
    assert_entity_values_binary(&reload(&bob));
}

#[test]
fn legacy_json_values_load_continue_and_are_rewritten_binary() {
    let (alice, bob) = super::selected_group_tests::pair();
    let (alice, bob) = (as_legacy_json(&alice), as_legacy_json(&bob));
    for state in [&alice, &bob] {
        assert!(state.kv.iter().all(|(_, v)| !v.starts_with(&BINARY_MAGIC)));
    }
    let (alice, wire, binding) = send(&alice, b"public dummy legacy");
    let bob = receive(&bob, wire, binding, b"public dummy legacy");
    let (alice, wire, binding) = send(&reload(&alice), b"public dummy again");
    let bob = receive(&reload(&bob), wire, binding, b"public dummy again");
    // An application message rewrites MessageSecrets (binary now); values it does
    // not write, such as Tree and GroupContext, stay legacy JSON until a later
    // write. The mixed state reloads and keeps working.
    let value_of = |state: &Snapshot, label: &[u8]| {
        state
            .kv
            .iter()
            .find(|(k, _)| k.starts_with(label))
            .map(|(_, v)| v.to_vec())
            .unwrap()
    };
    for state in [&alice, &bob] {
        let state = reload(state);
        assert!(value_of(&state, b"MessageSecrets").starts_with(&BINARY_MAGIC));
        assert!(!value_of(&state, b"Tree").starts_with(&BINARY_MAGIC));
        assert!(!value_of(&state, b"GroupContext").starts_with(&BINARY_MAGIC));
    }
    let (_, wire, binding) = send(&reload(&alice), b"public dummy mixed");
    let _ = receive(&reload(&bob), wire, binding, b"public dummy mixed");
}

#[test]
fn a_corrupted_binary_value_fails_closed_without_panic() {
    let (alice, _bob) = super::selected_group_tests::pair();
    let alice = reload(&alice);
    let entries: Vec<(Vec<u8>, Vec<u8>)> = alice
        .kv
        .iter()
        .map(|(key, value)| {
            let mut bytes = value.to_vec();
            if key.starts_with(b"Tree") {
                bytes.truncate(bytes.len() / 2);
            }
            (key.clone(), bytes)
        })
        .collect();
    let mut broken = alice.clone();
    broken.kv = SharedMap::try_from_iter(entries).unwrap();
    let encoded = broken.encode_compact_secret().unwrap();
    assert!(matches!(
        Snapshot::decode_secret(&encoded),
        Err(Error::StateUnavailable)
    ));
}
