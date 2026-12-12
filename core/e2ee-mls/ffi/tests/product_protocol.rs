/*
 * chrono-protocol
 * product_protocol.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! C ABI checks use disposable dummy keys and never format secret responses.
use chrono_protocol_mls::binding::{CredentialBinding, ENROLLMENT_DOMAIN};
use chrono_protocol_mls_ffi::{st_mls_evaluate, st_mls_free};
use serde_json::{json, Value};
use zeroize::Zeroize;

fn call(request: Value) -> Value {
    let mut bytes = serde_json::to_vec(&request).unwrap();
    // SAFETY: input lives across synchronous evaluation, output copied before free.
    let buffer = unsafe { st_mls_evaluate(bytes.as_ptr(), bytes.len()) };
    let out = serde_json::from_slice(unsafe { std::slice::from_raw_parts(buffer.ptr, buffer.len) })
        .unwrap();
    unsafe { st_mls_free(buffer) };
    bytes.zeroize();
    out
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

fn ok(request: Value) -> Value {
    let out = call(request);
    assert!(out["status"] == 0);
    out
}

#[test]
fn public_identity_enrollment_signature_and_package_reference_cross_abi() {
    let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    let public = ok(json!({"operation":"public_identity","state":a["state"]}));
    assert!(
        public["identity"] == json!(identity(1))
            && public["public_key"].as_array().unwrap().len() == 32
    );
    assert!(public.get("state").is_none());
    let mut content = ENROLLMENT_DOMAIN.to_vec();
    content.extend([1; 16]);
    content.extend(identity(1));
    content.extend(
        public["public_key"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u8),
    );
    content.extend([2; 32]);
    content.extend(123_u64.to_be_bytes());
    let signed = ok(json!({"operation":"sign_enrollment","state":a["state"],"body":content}));
    assert!(signed["signature"].as_array().unwrap().len() == 64 && signed.get("state").is_none());
    let package = ok(json!({"operation":"key_package","state":a["state"]}));
    let checked = ok(
        json!({"operation":"verify_key_package","identity":public["identity"],"public_key":public["public_key"],"key_package":package["wire"]}),
    );
    assert!(
        checked["key_package_ref"].as_array().unwrap().len() == 32
            && checked.get("state").is_none()
    );
    assert!(
        call(
            json!({"operation":"verify_key_package","identity":identity(2),"public_key":public["public_key"],"key_package":package["wire"]})
        )["status"]
            != 0
    );
}

#[test]
fn activation_ownership_uses_separate_abi_without_returning_or_mutating_state() {
    use chrono_protocol_mls::{activation::*, Snapshot};
    use chrono_protocol_mls_ffi::{st_mls_evaluate_separate, st_mls_free_separate};
    let credential = CredentialBinding {
        environment: 1,
        account: [1; 16],
        device: [2; 16],
        identity_epoch: 2,
    }
    .encode()
    .unwrap();
    let state = Snapshot::bootstrap(&credential).unwrap();
    let mut secret = state.encode_secret().unwrap();
    let binding = OwnershipBinding {
        operation_id: vec![3; 16],
        old_identity_id: vec![4; 16],
        old_identity_epoch: 1,
        new_credential: credential,
        new_public_key: state.public_identity().1.to_vec(),
        nonce: vec![5; 32],
        expires_at: 2000,
    };
    let challenge = binding.signing_content(1000).unwrap();
    let request = OwnershipSignRequest {
        binding,
        challenge,
        now_milliseconds: 1000,
    };
    let body = serde_json::to_vec(&request).unwrap();
    let metadata =
        serde_json::to_vec(&json!({"operation":"sign_activation_ownership","body":body})).unwrap();
    // SAFETY: original owned buffers remain readable until the synchronous call
    // finishes; both result allocations are freed exactly once by parent free.
    let response = unsafe {
        st_mls_evaluate_separate(
            metadata.as_ptr(),
            metadata.len(),
            secret.as_ptr(),
            secret.len(),
        )
    };
    assert_eq!(response.state.len, 0);
    let result: Value = serde_json::from_slice(unsafe {
        std::slice::from_raw_parts(response.response.ptr, response.response.len)
    })
    .unwrap();
    assert!(
        result["status"] == 0
            && result["signature"].as_array().unwrap().len() == 64
            && result.get("state").is_none()
    );
    unsafe { st_mls_free_separate(response) };
    assert!(secret == state.encode_secret().unwrap());
    secret.zeroize();
    let rejected = call(
        json!({"operation":"sign_activation_ownership","state":state.encode_secret().unwrap(),"body":[1,2,3]}),
    );
    assert!(rejected["status"] != 0 && rejected.get("signature").is_none());
}

#[test]
fn bound_application_crosses_abi_without_accepting_altered_outer_identity() {
    let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    let b = ok(json!({"operation":"bootstrap_bound","identity":identity(2)}));
    let ap = ok(json!({"operation":"public_identity","state":a["state"]}));
    let bp = ok(json!({"operation":"public_identity","state":b["state"]}));
    let package = ok(json!({"operation":"key_package","state":b["state"]}));
    let open = ok(
        json!({"operation":"open_pinned","state":a["state"],"group_id":vec![4;16],"peer_identity":identity(2),"key_package":package["wire"],"public_key":bp["public_key"]}),
    );
    let b = ok(
        json!({"operation":"join_pinned","state":package["state"],"group_id":vec![4;16],"peer_identity":identity(1),"welcome":open["welcome"],"public_key":ap["public_key"]}),
    );
    let a = ok(json!({"operation":"merge","state":open["state"]}));
    let route = json!({"version":1,"environment":1,"thread_id":vec![3;16],"group_id":vec![4;16],"group_generation":1,"mls_epoch":1,
        "sender_credential":identity(1),"recipient_credential":identity(2),"logical_id":vec![5;16],"attempt_id":vec![6;16]});
    let body = b"dummy-product-ffi-canary".to_vec();
    let a = ok(json!({"operation":"send_bound","state":a["state"],"binding":route,"body":body}));
    let mut altered = route.clone();
    altered["thread_id"] = json!(vec![7; 16]);
    assert!(
        call(
            json!({"operation":"receive_bound","state":b["state"],"binding":altered,"wire":a["wire"]})
        )["status"]
            != 0
    );
    let received = ok(
        json!({"operation":"receive_bound","state":b["state"],"binding":route,"wire":a["wire"]}),
    );
    assert!(received["plaintext"] == json!(body));
}

#[test]
fn private_control_crosses_abi_and_cannot_be_smuggled_into_legacy_send() {
    let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    let b = ok(json!({"operation":"bootstrap_bound","identity":identity(2)}));
    let ap = ok(json!({"operation":"public_identity","state":a["state"]}));
    let bp = ok(json!({"operation":"public_identity","state":b["state"]}));
    let package = ok(json!({"operation":"key_package","state":b["state"]}));
    let opened = ok(
        json!({"operation":"open_pinned","state":a["state"],"group_id":vec![4;16],"peer_identity":identity(2),"key_package":package["wire"],"public_key":bp["public_key"]}),
    );
    let b = ok(
        json!({"operation":"join_pinned","state":package["state"],"group_id":vec![4;16],"peer_identity":identity(1),"welcome":opened["welcome"],"public_key":ap["public_key"]}),
    );
    let a = ok(json!({"operation":"merge","state":opened["state"]}));
    let route = json!({"version":1,"environment":1,"thread_id":vec![3;16],"group_id":vec![4;16],"group_generation":1,"mls_epoch":1,
        "sender_credential":identity(1),"recipient_credential":identity(2),"logical_id":vec![5;16],"attempt_id":vec![6;16],"delivery_class":1});
    let control =
        json!({"version":1,"kind":5,"target_logical_id":vec![8;16],"revision":1,"emoji":""});
    let request = json!({"operation":"send_bound_control","state":a["state"],"binding":route,"body":[],"attachments":[],"control":control});
    for key in ["control", "attachments", "binding"] {
        let mut invalid = request.clone();
        invalid.as_object_mut().unwrap().remove(key);
        assert!(call(invalid)["status"] != 0);
    }
    let mut smuggled = request.clone();
    smuggled["operation"] = json!("send_bound");
    assert!(call(smuggled)["status"] != 0);
    let mut unknown = request.clone();
    unknown["control"]["plaintext_target"] = json!("not allowed");
    assert!(call(unknown)["status"] != 0);
    let sent = ok(request);
    let mut changed = route.clone();
    changed["delivery_class"] = json!(0);
    let denied = call(
        json!({"operation":"receive_bound","state":b["state"],"binding":changed,"wire":sent["wire"]}),
    );
    assert!(denied["status"] != 0 && denied.get("state").is_none());
    let received = ok(
        json!({"operation":"receive_bound","state":b["state"],"binding":route,"wire":sent["wire"]}),
    );
    assert!(
        received["control"] == control
            && received["plaintext"] == json!([])
            && received["attachments"] == json!([])
    );
}

#[test]
fn new_abi_fields_are_strict_and_cannot_turn_into_signing_oracles() {
    assert!(call(json!({"operation":"bootstrap_bound","identity":[1]}))["status"] != 0);
    let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    assert!(
        call(json!({"operation":"sign_enrollment","state":a["state"],"body":[1,2,3]}))["status"]
            != 0
    );
    assert!(
        call(json!({"operation":"public_identity","state":a["state"],"body":[1]}))["status"] != 0
    );
    assert!(
        call(json!({"operation":"public_identity","state":a["state"],"unexpected":true}))["status"]
            != 0
    );
}

#[test]
fn attachment_manifest_crosses_abi_and_is_returned_only_after_route_authentication() {
    let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    let b = ok(json!({"operation":"bootstrap_bound","identity":identity(2)}));
    let ap = ok(json!({"operation":"public_identity","state":a["state"]}));
    let bp = ok(json!({"operation":"public_identity","state":b["state"]}));
    let package = ok(json!({"operation":"key_package","state":b["state"]}));
    let open = ok(
        json!({"operation":"open_pinned","state":a["state"],"group_id":vec![4;16],"peer_identity":identity(2),"key_package":package["wire"],"public_key":bp["public_key"]}),
    );
    let b = ok(
        json!({"operation":"join_pinned","state":package["state"],"group_id":vec![4;16],"peer_identity":identity(1),"welcome":open["welcome"],"public_key":ap["public_key"]}),
    );
    let a = ok(json!({"operation":"merge","state":open["state"]}));
    let mut route = json!({"version":1,"environment":1,"thread_id":vec![3;16],"group_id":vec![4;16],"group_generation":1,"mls_epoch":1,
        "sender_credential":identity(1),"recipient_credential":identity(2),"logical_id":vec![5;16],"attempt_id":vec![6;16]});
    route["blob_ids"] = json!([vec![8; 16]]);
    let body: Vec<u8> = vec![];
    let attachments = json!([{"blob_id":vec![8;16],"representation_id":vec![9;16],"content_key":vec![10;32],"cipher_sha256":vec![11;32],"plaintext_length":1024,"file_name":"dummy.jpg","mime_type":"image/jpeg","width":10,"height":10,"duration_ms":0,"format_version":1}]);
    let a = ok(
        json!({"operation":"send_bound_attachments","state":a["state"],"binding":route,"body":body,"attachments":attachments}),
    );
    let mut altered = route.clone();
    altered["thread_id"] = json!(vec![7; 16]);
    assert!(
        call(
            json!({"operation":"receive_bound","state":b["state"],"binding":altered,"wire":a["wire"]})
        )["status"]
            != 0
    );
    let received = ok(
        json!({"operation":"receive_bound","state":b["state"],"binding":route,"wire":a["wire"]}),
    );
    assert!(received["plaintext"] == json!(body));
    assert!(received["attachments"] == attachments);
}

fn separate_call(mut request: Value) -> Value {
    use chrono_protocol_mls_ffi::{st_mls_evaluate_separate, st_mls_free_separate};
    let mut state: Vec<u8> = request
        .as_object_mut()
        .unwrap()
        .remove("state")
        .map(|v| serde_json::from_value(v).unwrap())
        .unwrap_or_default();
    let mut bytes = serde_json::to_vec(&request).unwrap();
    let output = unsafe {
        st_mls_evaluate_separate(bytes.as_ptr(), bytes.len(), state.as_ptr(), state.len())
    };
    let mut value: Value = serde_json::from_slice(unsafe {
        std::slice::from_raw_parts(output.response.ptr, output.response.len)
    })
    .unwrap();
    assert!(value.get("state").is_none());
    if output.state.len > 0 {
        let raw = unsafe { std::slice::from_raw_parts(output.state.ptr, output.state.len) };
        value["state"] = json!(raw);
    }
    unsafe { st_mls_free_separate(output) };
    state.zeroize();
    bytes.zeroize();
    value
}

#[test]
fn separate_binary_state_rejects_ambiguous_metadata_and_invalid_ranges() {
    use chrono_protocol_mls_ffi::{st_mls_evaluate_separate, st_mls_free_separate};
    let a = separate_call(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    assert!(a["status"] == 0);
    let old = ok(json!({"operation":"public_identity","state":a["state"]}));
    let new = separate_call(json!({"operation":"public_identity","state":a["state"]}));
    assert!(old == new);
    for metadata in [
        b"{\"operation\":\"inspect\",\"state\":null}".as_slice(),
        b"{\"operation\":\"inspect\",\"state\":[]}",
    ] {
        let out = unsafe {
            st_mls_evaluate_separate(metadata.as_ptr(), metadata.len(), std::ptr::null(), 0)
        };
        let value: Value = serde_json::from_slice(unsafe {
            std::slice::from_raw_parts(out.response.ptr, out.response.len)
        })
        .unwrap();
        assert!(value == json!({"status":1}) && out.state.len == 0);
        unsafe { st_mls_free_separate(out) };
    }
    let metadata = br#"{"operation":"inspect"}"#;
    for length in [1, chrono_protocol_mls_ffi::MAX_STATE + 1] {
        let out = unsafe {
            st_mls_evaluate_separate(metadata.as_ptr(), metadata.len(), std::ptr::null(), length)
        };
        let value: Value = serde_json::from_slice(unsafe {
            std::slice::from_raw_parts(out.response.ptr, out.response.len)
        })
        .unwrap();
        assert!(value == json!({"status":1}) && out.state.len == 0);
        unsafe { st_mls_free_separate(out) };
    }
}

#[test]
fn separate_binary_state_preserves_pinned_attachment_message_roundtrip() {
    let call = separate_call;
    let ok = |request: Value| {
        let out = separate_call(request);
        assert!(out["status"] == 0);
        out
    };
    let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    let b = ok(json!({"operation":"bootstrap_bound","identity":identity(2)}));
    let ap = ok(json!({"operation":"public_identity","state":a["state"]}));
    let bp = ok(json!({"operation":"public_identity","state":b["state"]}));
    let package = ok(json!({"operation":"key_package","state":b["state"]}));
    let open = ok(
        json!({"operation":"open_pinned","state":a["state"],"group_id":vec![4;16],"peer_identity":identity(2),"key_package":package["wire"],"public_key":bp["public_key"]}),
    );
    let b = ok(
        json!({"operation":"join_pinned","state":package["state"],"group_id":vec![4;16],"peer_identity":identity(1),"welcome":open["welcome"],"public_key":ap["public_key"]}),
    );
    let a = ok(json!({"operation":"merge","state":open["state"]}));
    let mut route = json!({"version":1,"environment":1,"thread_id":vec![3;16],"group_id":vec![4;16],"group_generation":1,"mls_epoch":1,
        "sender_credential":identity(1),"recipient_credential":identity(2),"logical_id":vec![5;16],"attempt_id":vec![6;16]});
    route["blob_ids"] = json!([vec![8; 16]]);
    let body: Vec<u8> = vec![];
    let attachments = json!([{"blob_id":vec![8;16],"representation_id":vec![9;16],"content_key":vec![10;32],"cipher_sha256":vec![11;32],"plaintext_length":1024,"file_name":"dummy.jpg","mime_type":"image/jpeg","width":10,"height":10,"duration_ms":0,"format_version":1}]);
    let a = ok(
        json!({"operation":"send_bound_attachments","state":a["state"],"binding":route,"body":body,"attachments":attachments}),
    );
    let mut altered = route.clone();
    altered["thread_id"] = json!(vec![7; 16]);
    assert!(
        call(
            json!({"operation":"receive_bound","state":b["state"],"binding":altered,"wire":a["wire"]})
        )["status"]
            != 0
    );
    let received = ok(
        json!({"operation":"receive_bound","state":b["state"],"binding":route,"wire":a["wire"]}),
    );
    assert!(received["plaintext"] == json!(body));
    assert!(received["attachments"] == attachments);
}

#[test]
fn readonly_group_inventory_crosses_both_abis_without_returning_secret_state() {
    let a = ok(json!({"operation":"bootstrap_bound","identity":identity(1)}));
    let empty = ok(json!({"operation":"inspect_groups","state":a["state"]}));
    assert!(empty["groups"] == json!([]) && empty["revision"].is_u64());
    assert!(empty.get("state").is_none());
    let b = ok(json!({"operation":"bootstrap_bound","identity":identity(2)}));
    let bp = ok(json!({"operation":"public_identity","state":b["state"]}));
    let package = ok(json!({"operation":"key_package","state":b["state"]}));
    let open = ok(
        json!({"operation":"open_pinned","state":a["state"],"group_id":vec![4;16],"peer_identity":identity(2),"key_package":package["wire"],"public_key":bp["public_key"]}),
    );
    let pending = ok(json!({"operation":"inspect_groups","state":open["state"]}));
    assert!(pending["groups"][0]["pending_commit"] == true);
    let accepted = ok(json!({"operation":"merge","state":open["state"]}));
    let inspected = ok(json!({"operation":"inspect_groups","state":accepted["state"]}));
    assert!(
        inspected["groups"] == json!([{"group_id":vec![4;16],"epoch":1,"pending_commit":false}])
    );
    assert!(inspected.get("state").is_none() && inspected.get("identity").is_none());
    let separate = separate_call(json!({"operation":"inspect_groups","state":accepted["state"]}));
    assert!(separate["status"] == 0 && separate["groups"] == inspected["groups"]);
    assert!(separate.get("state").is_none() && separate["revision"] == inspected["revision"]);
    assert!(
        call(json!({"operation":"inspect_groups","state":accepted["state"],"body":[1]}))["status"]
            != 0
    );
}

#[test]
fn closed_unopened_discard_crosses_both_abis_and_rejects_extra_or_stale_fields() {
    for call in [
        call as fn(Value) -> Value,
        separate_call as fn(Value) -> Value,
    ] {
        let a = call(json!({"operation":"bootstrap_bound","identity":identity(1)}));
        let b = call(json!({"operation":"bootstrap_bound","identity":identity(2)}));
        let bp = call(json!({"operation":"public_identity","state":b["state"]}));
        let kp = call(json!({"operation":"key_package","state":b["state"]}));
        let opened = call(
            json!({"operation":"open_pinned","state":a["state"],"group_id":vec![7;16],
            "peer_identity":identity(2),"key_package":kp["wire"],"public_key":bp["public_key"]}),
        );
        assert!(opened["status"] == 0);
        let inv = call(json!({"operation":"inspect_groups","state":opened["state"]}));
        let revision = inv["revision"].as_u64().unwrap();
        for body in [
            json!({"group_id":vec![7;16],"expected_revision":revision+1}),
            json!({"group_id":vec![7;16],"expected_revision":revision,"approved":true}),
        ] {
            let bytes = serde_json::to_vec(&body).unwrap();
            let refused = call(
                json!({"operation":"discard_unopened_group","state":opened["state"],"body":bytes}),
            );
            assert!(refused["status"] != 0 && refused.get("state").is_none());
        }
        let body = serde_json::to_vec(&json!({"group_id":vec![7;16],"expected_revision":revision}))
            .unwrap();
        let extra = call(
            json!({"operation":"discard_unopened_group","state":opened["state"],"body":body,"group_id":vec![7;16]}),
        );
        assert!(extra["status"] != 0 && extra.get("state").is_none());
        let discarded =
            call(json!({"operation":"discard_unopened_group","state":opened["state"],"body":body}));
        assert!(
            discarded["status"] == 0
                && discarded.get("state").is_some()
                && discarded.get("wire").is_none()
        );
        let inv = call(json!({"operation":"inspect_groups","state":discarded["state"]}));
        assert!(inv["groups"] == json!([]));
        let public = call(json!({"operation":"public_identity","state":discarded["state"]}));
        assert!(public["identity"] == json!(identity(1)));
        let merged = call(json!({"operation":"merge","state":opened["state"]}));
        let inv = call(json!({"operation":"inspect_groups","state":merged["state"]}));
        let body =
            serde_json::to_vec(&json!({"group_id":vec![7;16],"expected_revision":inv["revision"]}))
                .unwrap();
        let refused =
            call(json!({"operation":"discard_unopened_group","state":merged["state"],"body":body}));
        assert!(refused["status"] != 0 && refused.get("state").is_none());
    }
}
