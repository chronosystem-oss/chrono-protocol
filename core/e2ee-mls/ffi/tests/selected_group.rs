/*
 * chrono-protocol
 * selected_group.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Real C ABI, dynamic dummy state only. Never print secret responses.
use chrono_protocol_mls::{
    binding::{CredentialBinding, RoutingBinding},
    Snapshot,
};
use chrono_protocol_mls_ffi::{st_mls_evaluate, st_mls_free};
use serde_json::{json, Value};
use zeroize::Zeroizing;

fn call(request: Value) -> Value {
    let bytes = Zeroizing::new(serde_json::to_vec(&request).unwrap());
    // SAFETY: the synchronous input is live and the returned buffer is freed
    // once after copying; only the public dummy test owns these pointers.
    unsafe {
        let buffer = st_mls_evaluate(bytes.as_ptr(), bytes.len());
        let result =
            serde_json::from_slice(std::slice::from_raw_parts(buffer.ptr, buffer.len)).unwrap();
        st_mls_free(buffer);
        result
    }
}
fn ok(request: Value) -> Value {
    let response = call(request);
    assert!(response["status"] == 0, "dummy ABI operation rejected");
    response
}
fn reject(request: Value) {
    let response = call(request);
    assert!(
        response["status"] != 0 && response.as_object().unwrap().len() == 1,
        "failure exposed partial result"
    );
}
fn identity(value: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [value; 16],
        device: [value + 10; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}
fn bytes(value: &Value) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(serde_json::from_value(value.clone()).unwrap())
}
fn separate(mut request: Value) -> Value {
    use chrono_protocol_mls_ffi::{st_mls_evaluate_separate, st_mls_free_separate};
    let state = request.as_object_mut().unwrap().remove("state").unwrap();
    let state = bytes(&state);
    let metadata = Zeroizing::new(serde_json::to_vec(&request).unwrap());
    // SAFETY: both slices live until the synchronous call returns. The whole
    // returned allocation is copied and freed exactly once by its parent API.
    unsafe {
        let result = st_mls_evaluate_separate(
            metadata.as_ptr(),
            metadata.len(),
            state.as_ptr(),
            state.len(),
        );
        let mut response: Value = serde_json::from_slice(std::slice::from_raw_parts(
            result.response.ptr,
            result.response.len,
        ))
        .unwrap();
        if result.state.len > 0 {
            response["state"] = json!(std::slice::from_raw_parts(
                result.state.ptr,
                result.state.len
            ));
        }
        st_mls_free_separate(result);
        response
    }
}
fn establish(a: Value, b: Value, group: u8) -> (Value, Value) {
    let own = ok(json!({"operation":"public_identity","state":a}));
    let peer = ok(json!({"operation":"public_identity","state":b}));
    let package = ok(json!({"operation":"key_package","state":b}));
    let opened = ok(
        json!({"operation":"open_pinned","state":a,"group_id":vec![group;16],
        "peer_identity":identity(2),"public_key":peer["public_key"],"key_package":package["wire"]}),
    );
    let joined = ok(
        json!({"operation":"join_pinned","state":package["state"],"group_id":vec![group;16],
        "peer_identity":identity(1),"public_key":own["public_key"],"welcome":opened["welcome"]}),
    );
    let merged = ok(json!({"operation":"merge","state":opened["state"]}));
    (merged["state"].clone(), joined["state"].clone())
}
fn fixture() -> (Value, Value) {
    let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    let b = ok(json!({"operation":"bootstrap_bound","identity":identity(2)}));
    let (a, b) = establish(a["state"].clone(), b["state"].clone(), 55);
    let (a, b) = establish(a, b, 56);
    // Keep current group A while the new operation explicitly targets B.
    let a = ok(json!({"operation":"select_group","state":a,"group_id":vec![55;16]}));
    let b = ok(json!({"operation":"select_group","state":b,"group_id":vec![55;16]}));
    (a["state"].clone(), b["state"].clone())
}
fn routing(epoch: u64) -> RoutingBinding {
    RoutingBinding {
        version: 1,
        environment: 1,
        thread_id: vec![9; 16],
        group_id: vec![56; 16],
        group_generation: 1,
        mls_epoch: epoch,
        sender_credential: identity(1),
        recipient_credential: identity(2),
        logical_id: vec![12; 16],
        attempt_id: vec![13; 16],
        blob_ids: vec![],
        delivery_class: 0,
    }
}

#[test]
fn group_operations_cross_abi_select_exact_group_and_interoperate_with_legacy_reader() {
    let (a, b) = fixture();
    let revision = Snapshot::decode_secret(&bytes(&a)).unwrap().revision;
    let sent = ok(
        json!({"operation":"group_send_bound","state":a,"group_id":vec![56;16],"body":b"dummy", "binding":routing(0)}),
    );
    let secret = bytes(&sent["state"]);
    assert!(secret.starts_with(b"STMLSC20"));
    assert!(Snapshot::decode_secret(&secret).unwrap().revision == revision + 2);
    let epoch = sent["epoch"].as_u64().unwrap();
    assert!(epoch > 0);
    assert!(sent["effective_binding"] == json!(routing(epoch)));
    let mut bad_wire: Vec<u8> = serde_json::from_value(sent["wire"].clone()).unwrap();
    let last = bad_wire.len() - 1;
    bad_wire[last] ^= 1;
    reject(
        json!({"operation":"group_receive_bound","state":b,"group_id":vec![56;16],"wire":bad_wire,"binding":routing(epoch)}),
    );
    let received = ok(
        json!({"operation":"group_receive_bound","state":b,"group_id":vec![56;16],"wire":sent["wire"],"binding":routing(epoch)}),
    );
    assert!(received["plaintext"] == json!(b"dummy".to_vec()));
    assert!(received.get("effective_binding").is_none());
    reject(
        json!({"operation":"group_receive_bound","state":received["state"],"group_id":vec![56;16],"wire":sent["wire"],"binding":routing(epoch)}),
    );
    let legacy =
        ok(json!({"operation":"select_group","state":sent["state"],"group_id":vec![56;16]}));
    // Every writer uses the compact codec; the legacy reader accepts it.
    assert!(bytes(&legacy["state"]).starts_with(b"STMLSC20"));
    let next = ok(
        json!({"operation":"send_bound","state":legacy["state"],"body":b"next","binding":routing(epoch)}),
    );
    let final_received = ok(
        json!({"operation":"group_receive_bound","state":received["state"],"group_id":vec![56;16],"wire":next["wire"],"binding":routing(epoch)}),
    );
    assert!(final_received["plaintext"] == json!(b"next".to_vec()));
}

#[test]
fn group_operation_fields_and_templates_are_fail_closed() {
    let (a, b) = fixture();
    let good = json!({"operation":"group_send_bound","state":a,"group_id":vec![56;16],"body":b"dummy","binding":routing(0)});
    for field in ["state", "group_id", "body", "binding"] {
        let mut request = good.clone();
        request.as_object_mut().unwrap().remove(field);
        reject(request);
    }
    for field in [
        "identity",
        "public_key",
        "peer_identity",
        "key_package",
        "welcome",
        "wire",
        "attachments",
        "control",
    ] {
        let mut request = good.clone();
        request[field] = json!([]);
        reject(request);
    }
    for name in [
        "group_open",
        "group_key_package",
        "group_select_group",
        "group_inspect",
        "group_send",
        "group_receive",
    ] {
        let mut request = good.clone();
        request["operation"] = name.into();
        reject(request);
    }
    for group in [vec![], vec![56; 15], vec![56; 17], vec![99; 16]] {
        let mut request = good.clone();
        request["group_id"] = json!(group);
        reject(request);
    }
    let mut non_template = good.clone();
    non_template["binding"] = json!(routing(1));
    reject(non_template);
    let mut wrong_own = routing(0);
    wrong_own.sender_credential = identity(3);
    let mut request = good.clone();
    request["binding"] = json!(wrong_own);
    reject(request);
    let sent = ok(good);
    // A signed received binding is never repaired from a zero epoch template.
    reject(
        json!({"operation":"group_receive_bound","state":b,"group_id":vec![56;16],"wire":sent["wire"],"binding":routing(0)}),
    );
}

#[test]
fn grouped_revision_overflow_and_compact_damage_return_status_only() {
    let (a, _) = fixture();
    // The fixture is compact now; re-encode it as the JSON an earlier version wrote.
    let json_state = Zeroizing::new(
        Snapshot::decode_secret(&bytes(&a))
            .unwrap()
            .encode_secret()
            .unwrap(),
    );
    let mut state: Value = serde_json::from_slice(&json_state).unwrap();
    state["revision"] = (u64::MAX - 1).into();
    let state = Zeroizing::new(serde_json::to_vec(&state).unwrap());
    reject(
        json!({"operation":"group_send_bound","state":state.as_slice(),"group_id":vec![56;16],"body":b"dummy","binding":routing(0)}),
    );
    let sent = ok(
        json!({"operation":"group_send_bound","state":a,"group_id":vec![56;16],"body":b"dummy","binding":routing(0)}),
    );
    let mut damaged = bytes(&sent["state"]);
    damaged.pop();
    reject(json!({"operation":"group_update","state":damaged.as_slice(),"group_id":vec![56;16]}));
    assert!(Snapshot::decode_secret(&bytes(&a)).is_ok());
}

#[test]
fn selected_group_operations_use_the_actual_binary_state_sidecar() {
    let (a, b) = fixture();
    let sent = separate(
        json!({"operation":"group_send_bound","state":a,"group_id":vec![56;16],"body":b"sidecar","binding":routing(0)}),
    );
    assert!(sent["status"] == 0 && bytes(&sent["state"]).starts_with(b"STMLSC20"));
    let epoch = sent["epoch"].as_u64().unwrap();
    let received = separate(
        json!({"operation":"group_receive_bound","state":b,"group_id":vec![56;16],"wire":sent["wire"],"binding":routing(epoch)}),
    );
    assert!(received["status"] == 0 && received["plaintext"] == json!(b"sidecar".to_vec()));
    let rejected = separate(
        json!({"operation":"group_send_bound","state":sent["state"],"group_id":vec![56;16],"body":b"sidecar","binding":routing(epoch)}),
    );
    assert!(rejected["status"] != 0 && rejected.as_object().unwrap().len() == 1);
}

#[test]
fn group_export_secret_crosses_both_abis_without_state_and_rejects_bad_fields() {
    let (a, b) = fixture();
    let export = json!({"label":"Chrono test exporter v1","context":[1,2,3],"length":32});
    let ra = ok(
        json!({"operation":"group_export_secret","state":a,"group_id":vec![56;16],"export":export}),
    );
    let rb = separate(
        json!({"operation":"group_export_secret","state":b,"group_id":vec![56;16],"export":export}),
    );
    assert!(rb["status"] == 0, "separate exporter rejected");
    assert!(
        ra["secret"] == rb["secret"],
        "members derived different secrets"
    );
    assert!(bytes(&ra["secret"]).len() == 32 && ra["epoch"] == 1 && rb["epoch"] == 1);
    // Read-only: no state is returned by either ABI.
    assert!(ra.get("state").is_none() && rb.get("state").is_none());
    let other = ok(
        json!({"operation":"group_export_secret","state":a,"group_id":vec![55;16],"export":export}),
    );
    assert!(
        other["secret"] != ra["secret"],
        "different groups exported the same secret"
    );
    // Missing or misplaced export fields, extra fields and bad ranges are rejected without partial output.
    reject(json!({"operation":"group_export_secret","state":a,"group_id":vec![56;16]}));
    reject(json!({"operation":"group_update","state":a,"group_id":vec![56;16],"export":export}));
    reject(
        json!({"operation":"group_export_secret","state":a,"group_id":vec![56;16],"export":export,"body":[1]}),
    );
    reject(
        json!({"operation":"group_export_secret","state":a,"group_id":vec![56;16],
        "export":{"label":"x","context":[],"length":32,"extra":1}}),
    );
    reject(
        json!({"operation":"group_export_secret","state":a,"group_id":vec![56;16],
        "export":{"label":"","context":[],"length":32}}),
    );
    reject(
        json!({"operation":"group_export_secret","state":a,"group_id":vec![56;16],
        "export":{"label":"x","context":[],"length":65}}),
    );
    reject(
        json!({"operation":"group_export_secret","state":a,"group_id":vec![57;16],"export":export}),
    );
}
