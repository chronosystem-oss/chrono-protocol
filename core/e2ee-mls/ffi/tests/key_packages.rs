/*
 * chrono-protocol
 * key_packages.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/07.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! inspect_key_packages / discard_key_packages over the real C ABI, in JSON and
//! separate-state modes. Dummy states only; secret responses are never printed.
use chrono_protocol_mls::binding::CredentialBinding;
use chrono_protocol_mls_ffi::{
    st_mls_evaluate, st_mls_evaluate_separate, st_mls_free, st_mls_free_separate, StMlsEvaluation,
};
use serde_json::{json, Value};
use zeroize::Zeroizing;

fn call(request: Value) -> Value {
    let bytes = Zeroizing::new(serde_json::to_vec(&request).unwrap());
    // SAFETY: the synchronous input is live; the output is copied, then freed once.
    unsafe {
        let buffer = st_mls_evaluate(bytes.as_ptr(), bytes.len());
        let result =
            serde_json::from_slice(std::slice::from_raw_parts(buffer.ptr, buffer.len)).unwrap();
        st_mls_free(buffer);
        result
    }
}

/// Separate mode: returns the metadata and the next state bytes.
fn separate(request: Value, state: &[u8]) -> (Value, Zeroizing<Vec<u8>>) {
    let bytes = Zeroizing::new(serde_json::to_vec(&request).unwrap());
    // SAFETY: both inputs are live for the call; outputs are copied, then the parent
    // is freed once.
    unsafe {
        let value: StMlsEvaluation =
            st_mls_evaluate_separate(bytes.as_ptr(), bytes.len(), state.as_ptr(), state.len());
        let metadata = serde_json::from_slice(std::slice::from_raw_parts(
            value.response.ptr,
            value.response.len,
        ))
        .unwrap();
        let next = if value.state.len == 0 {
            Zeroizing::new(Vec::new())
        } else {
            Zeroizing::new(std::slice::from_raw_parts(value.state.ptr, value.state.len).to_vec())
        };
        st_mls_free_separate(value);
        (metadata, next)
    }
}

fn ok(request: Value) -> Value {
    let response = call(request);
    assert!(response["status"] == 0, "dummy ABI operation rejected");
    response
}

fn rejected(request: Value) -> u64 {
    let response = call(request);
    assert!(
        response["status"] != 0 && response.as_object().unwrap().len() == 1,
        "failure exposed partial result"
    );
    response["status"].as_u64().unwrap()
}

fn bob() -> (Value, Vec<Value>) {
    let identity = CredentialBinding {
        environment: 1,
        account: [2; 16],
        device: [22; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap();
    let mut state = ok(json!({"operation":"bootstrap_bound","identity":identity}))["state"].clone();
    let public = ok(json!({"operation":"public_identity","state":state}));
    let mut refs = Vec::new();
    for _ in 0..3 {
        let generated = ok(json!({"operation":"key_package","state":state}));
        state = generated["state"].clone();
        let verified = ok(
            json!({"operation":"verify_key_package","identity":public["identity"],
            "public_key":public["public_key"],"key_package":generated["wire"]}),
        );
        refs.push(verified["key_package_ref"].clone());
    }
    (state, refs)
}

fn listed(response: &Value) -> Vec<Value> {
    response["key_packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| package["key_package_ref"].clone())
        .collect()
}

fn body(refs: &[Value], revision: &Value) -> Value {
    let plan =
        serde_json::to_vec(&json!({"key_package_refs":refs,"expected_revision":revision})).unwrap();
    json!(plan)
}

#[test]
fn json_mode_lists_and_discards_named_packages() {
    let (state, refs) = bob();
    let inspected = ok(json!({"operation":"inspect_key_packages","state":state}));
    let mut expected = refs.clone();
    expected.sort_by_key(|value| value.to_string());
    let mut got = listed(&inspected);
    got.sort_by_key(|value| value.to_string());
    assert!(got == expected && inspected["key_packages"][0]["not_after"].as_u64().unwrap() > 0);
    let revision = inspected["revision"].clone();

    let discarded = ok(
        json!({"operation":"discard_key_packages","state":state,"body":body(&refs[..2], &revision)}),
    );
    let after = ok(json!({"operation":"inspect_key_packages","state":discarded["state"]}));
    assert!(listed(&after) == vec![refs[2].clone()]);
    assert!(after["revision"].as_u64() == revision.as_u64().map(|r| r + 1));

    // Stale revision, unknown reference and wrong fields fail with status only.
    rejected(
        json!({"operation":"discard_key_packages","state":discarded["state"],"body":body(&refs[2..], &revision)}),
    );
    rejected(
        json!({"operation":"discard_key_packages","state":state,"body":body(&[json!(vec![9; 32])], &revision)}),
    );
    rejected(json!({"operation":"discard_key_packages","state":state}));
    rejected(
        json!({"operation":"discard_key_packages","state":state,"body":json!(b"{\"key_package_refs\":[],\"expected_revision\":0,\"x\":1}".to_vec())}),
    );
    rejected(json!({"operation":"inspect_key_packages","state":state,"body":[1]}));
    rejected(json!({"operation":"inspect_key_packages"}));
}

#[test]
fn separate_mode_returns_the_discarded_state_as_the_sidecar() {
    let (state, refs) = bob();
    let bytes: Vec<u8> = serde_json::from_value(state).unwrap();
    let (inspected, none) = separate(json!({"operation":"inspect_key_packages"}), &bytes);
    assert!(inspected["status"] == 0 && none.is_empty() && listed(&inspected).len() == 3);
    let (discarded, next) = separate(
        json!({"operation":"discard_key_packages","body":body(&refs, &inspected["revision"])}),
        &bytes,
    );
    assert!(discarded["status"] == 0 && discarded.get("state").is_none() && !next.is_empty());
    let (after, _) = separate(json!({"operation":"inspect_key_packages"}), &next);
    assert!(after["status"] == 0 && listed(&after).is_empty());
}

/// Every state-returning operation writes the compact codec, and a
/// JSON state written by an earlier version is still accepted as input.
#[test]
fn returned_states_are_compact_and_json_states_remain_readable() {
    let compact = |value: &Value| -> bool {
        let bytes: Vec<u8> = serde_json::from_value(value.clone()).unwrap();
        bytes.starts_with(b"STMLSC20")
    };
    let identity = CredentialBinding {
        environment: 1,
        account: [3; 16],
        device: [23; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap();
    let boot = ok(json!({"operation":"bootstrap_bound","identity":identity}));
    assert!(compact(&boot["state"]), "bootstrap");
    let generated = ok(json!({"operation":"key_package","state":boot["state"]}));
    assert!(compact(&generated["state"]), "key_package");
    let inspected = ok(json!({"operation":"inspect_key_packages","state":generated["state"]}));
    let refs = listed(&inspected);
    let discarded = ok(
        json!({"operation":"discard_key_packages","state":generated["state"],"body":body(&refs, &inspected["revision"])}),
    );
    assert!(compact(&discarded["state"]), "discard_key_packages");

    // A JSON state (the earlier writer) is read and answered with a compact state.
    let json_state = chrono_protocol_mls::Snapshot::bootstrap(&identity)
        .unwrap()
        .encode_secret()
        .unwrap();
    assert!(json_state.first() == Some(&b'{'));
    let upgraded = ok(json!({"operation":"key_package","state":json_state}));
    assert!(compact(&upgraded["state"]), "JSON input, compact output");
    let (metadata, next) = separate(json!({"operation":"key_package"}), &json_state);
    assert!(
        metadata["status"] == 0 && next.starts_with(b"STMLSC20"),
        "separate mode"
    );
}

/// State parts over the separate entry: split a whole state, then
/// evaluate with only the parts an operation needs. Missing parts fail closed.
#[test]
fn parts_container_round_trip_over_the_separate_entry() {
    let (state, _) = bob();
    let whole: Vec<u8> = serde_json::from_value(state).unwrap();
    let (split, container) = separate(json!({"operation":"state_split"}), &whole);
    assert!(split["status"] == 0 && container.starts_with(b"STMLSPT1"));
    let parts = chrono_protocol_mls::partition::read_container(&container).unwrap();
    assert!(parts.key_packages.is_some() && parts.groups.is_empty() && parts.deleted.is_empty());

    // With the inventory: a new KeyPackage comes back in a container with the inventory.
    let input = chrono_protocol_mls::partition::write_container(
        &parts.core,
        parts.key_packages.as_deref().map(|v| v.as_slice()),
        &[],
    )
    .unwrap();
    let (generated, next) = separate(json!({"operation":"key_package"}), &input);
    assert!(generated["status"] == 0 && next.starts_with(b"STMLSPT1"));
    let next_parts = chrono_protocol_mls::partition::read_container(&next).unwrap();
    assert!(
        next_parts.key_packages.as_ref().unwrap().len()
            > parts.key_packages.as_ref().unwrap().len()
    );
    let (listed_now, _) = separate(json!({"operation":"inspect_key_packages"}), &next);
    assert!(listed_now["status"] == 0 && listed(&listed_now).len() == 4);

    // Without the inventory, inventory operations are refused instead of answering from a partial view.
    let core_only =
        chrono_protocol_mls::partition::write_container(&parts.core, None, &[]).unwrap();
    for operation in ["key_package", "inspect_key_packages"] {
        let (refused, none) = separate(json!({"operation":operation}), &core_only);
        assert!(refused["status"] != 0 && none.is_empty(), "{operation}");
    }
    // Operations that need only the core still work, and splitting a container is refused.
    let (public, _) = separate(json!({"operation":"public_identity"}), &core_only);
    assert!(public["status"] == 0);
    let (refused, _) = separate(json!({"operation":"state_split"}), &core_only);
    assert!(refused["status"] != 0);
    // Parts never travel inside the JSON entry.
    let bytes: Vec<u8> = core_only.to_vec();
    assert!(call(json!({"operation":"public_identity","state":bytes}))["status"] != 0);
    assert!(
        call(json!({"operation":"state_split","state":whole}))["status"] != 0,
        "no split over the JSON entry"
    );
}
