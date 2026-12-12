/*
 * chrono-protocol
 * sealed.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/08.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Sender hiding S2 over the real C ABI: envelope keys, sealing and opening, and an
//! MLS message carried inside an envelope. Dummy states only; nothing secret is printed.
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

fn body(value: Value) -> Value {
    json!(serde_json::to_vec(&value).unwrap())
}

fn identity(n: u8) -> Vec<u8> {
    CredentialBinding {
        environment: 1,
        account: [n; 16],
        device: [n + 20; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap()
}

struct Party {
    state: Value,
    identity: Value,
    key: Value,
}

fn person(n: u8) -> Party {
    let state = ok(json!({"operation":"bootstrap_bound","identity":identity(n)}))["state"].clone();
    let public = ok(json!({"operation":"public_identity","state":state}));
    Party {
        state,
        identity: public["identity"].clone(),
        key: public["public_key"].clone(),
    }
}

const MAILBOX: [u8; 16] = [7; 16];

fn rotate_body() -> Value {
    body(json!({"mailbox_id":MAILBOX}))
}

#[test]
fn json_mode_rotates_verifies_seals_and_opens() {
    let bob = person(2);
    let rotated =
        ok(json!({"operation":"sealed_key_rotate","state":bob.state,"body":rotate_body()}));
    assert!(rotated["key_version"] == 1 && rotated["public_key"].as_array().unwrap().len() == 1216);
    assert!(
        rotated["signature"].as_array().unwrap().len() == 64 && rotated.get("plaintext").is_none()
    );
    assert!(
        rotated["secret"].as_array().unwrap().len() == 32
            && rotated.as_object().unwrap().len() == 6
    );
    let verification = json!({"credential":bob.identity,"public_key":bob.key,"key_version":1,"mailbox_id":MAILBOX,
        "access_key":rotated["secret"],"sealed_public_key":rotated["public_key"],"signature":rotated["signature"]});
    ok(json!({"operation":"sealed_key_verify","body":body(verification.clone())}));
    let mut forged = verification.clone();
    forged["key_version"] = json!(2);
    assert!(rejected(json!({"operation":"sealed_key_verify","body":body(forged)})) == 3);
    // S3f: another mailbox or access key does not verify, and both fields are required.
    let mut other = verification.clone();
    other["mailbox_id"] = json!(vec![8u8; 16]);
    assert!(rejected(json!({"operation":"sealed_key_verify","body":body(other)})) == 3);
    let mut access: Vec<u8> = serde_json::from_value(verification["access_key"].clone()).unwrap();
    access[0] ^= 1;
    let mut other = verification.clone();
    other["access_key"] = json!(access);
    assert!(rejected(json!({"operation":"sealed_key_verify","body":body(other)})) == 3);
    let mut missing = verification.clone();
    missing.as_object_mut().unwrap().remove("access_key");
    assert!(rejected(json!({"operation":"sealed_key_verify","body":body(missing)})) == 1);

    let seal = |payload: Vec<u8>| {
        json!({"operation":"seal_envelope","body":body(json!({
        "sealed_public_key":rotated["public_key"],"key_version":1,"mailbox_id":MAILBOX,"payload":payload}))})
    };
    let sealed = ok(seal(b"payload".to_vec()));
    assert!(sealed.as_object().unwrap().len() == 2);
    let envelope = sealed["wire"].clone();
    let open = |state: &Value, mailbox: Vec<u8>, envelope: &Value| {
        json!({"operation":"open_envelope","state":state,
        "body":body(json!({"mailbox_id":mailbox,"envelope":envelope}))})
    };
    let opened = ok(open(&rotated["state"], MAILBOX.to_vec(), &envelope));
    assert!(opened["plaintext"] == json!(b"payload".to_vec()) && opened.get("state").is_none());

    // Misaddressed, tampered and unknown-version envelopes fail with status only.
    assert!(rejected(open(&rotated["state"], vec![8; 16], &envelope)) == 3);
    let mut tampered: Vec<u8> = serde_json::from_value(envelope.clone()).unwrap();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    assert!(rejected(open(&rotated["state"], MAILBOX.to_vec(), &json!(tampered))) == 3);
    assert!(
        rejected(open(&bob.state, MAILBOX.to_vec(), &envelope)) == 2,
        "a state without the key"
    );
    // Field allowlists and strict bodies.
    rejected(json!({"operation":"sealed_key_rotate","state":bob.state,"body":[1]}));
    rejected(json!({"operation":"sealed_key_rotate","state":bob.state}));
    rejected(
        json!({"operation":"sealed_key_rotate","state":bob.state,"body":body(json!({"mailbox_id":vec![0u8;16]}))}),
    );
    rejected(
        json!({"operation":"sealed_key_rotate","state":bob.state,"body":body(json!({"mailbox_id":MAILBOX,"extra":1}))}),
    );
    rejected(json!({"operation":"sealed_key_rotate","body":rotate_body()}));
    rejected(json!({"operation":"seal_envelope","state":bob.state,"body":body(json!({}))}));
    rejected(
        json!({"operation":"open_envelope","body":body(json!({"mailbox_id":MAILBOX,"envelope":envelope}))}),
    );
    rejected(
        json!({"operation":"seal_envelope","body":body(json!({"sealed_public_key":rotated["public_key"],
        "key_version":1,"mailbox_id":MAILBOX,"payload":[1],"extra":1}))}),
    );
    rejected(seal(Vec::new()));
}

#[test]
fn separate_mode_returns_the_rotated_state_as_the_sidecar() {
    let bob = person(2);
    let bytes: Vec<u8> = serde_json::from_value(bob.state).unwrap();
    let request = Zeroizing::new(
        serde_json::to_vec(&json!({"operation":"sealed_key_rotate","body":rotate_body()})).unwrap(),
    );
    // SAFETY: both inputs are live for the call; outputs are copied, then freed once.
    let (metadata, next): (Value, Vec<u8>) = unsafe {
        let value: StMlsEvaluation =
            st_mls_evaluate_separate(request.as_ptr(), request.len(), bytes.as_ptr(), bytes.len());
        let metadata = serde_json::from_slice(std::slice::from_raw_parts(
            value.response.ptr,
            value.response.len,
        ))
        .unwrap();
        let next = std::slice::from_raw_parts(value.state.ptr, value.state.len).to_vec();
        st_mls_free_separate(value);
        (metadata, next)
    };
    assert!(
        metadata["status"] == 0
            && metadata.get("state").is_none()
            && metadata["key_version"] == 1
            && !next.is_empty()
    );
}

/// The envelope carries a whole MLS message: Bob opens it, then MLS authenticates
/// the sender and the routing binding as before. A swapped binding is still rejected.
#[test]
fn an_mls_message_inside_an_envelope_is_opened_then_authenticated_by_mls() {
    let (alice, mut bob) = (person(1), person(2));
    let package = ok(json!({"operation":"key_package","state":bob.state}));
    bob.state = package["state"].clone();
    let group = vec![4u8; 16];
    let opened = ok(
        json!({"operation":"open_pinned","state":alice.state,"group_id":group,"peer_identity":identity(2),
        "key_package":package["wire"],"public_key":bob.key}),
    );
    let alice_state = ok(json!({"operation":"merge","state":opened["state"]}))["state"].clone();
    bob.state = ok(json!({"operation":"join_pinned","state":bob.state,"group_id":group,"peer_identity":identity(1),
        "welcome":opened["welcome"],"public_key":alice.key}))["state"].clone();
    let rotated =
        ok(json!({"operation":"sealed_key_rotate","state":bob.state,"body":rotate_body()}));
    bob.state = rotated["state"].clone();

    let route = |logical: u8| {
        json!({"version":1,"environment":1,"thread_id":vec![3u8;16],"group_id":group,"group_generation":1,
        "mls_epoch":1,"sender_credential":identity(1),"recipient_credential":identity(2),
        "logical_id":vec![logical;16],"attempt_id":vec![logical+1;16]})
    };
    let message = b"hidden sender".to_vec();
    let sent =
        ok(json!({"operation":"send_bound","state":alice_state,"binding":route(9),"body":message}));
    let envelope = ok(json!({"operation":"seal_envelope","body":body(json!({"sealed_public_key":rotated["public_key"],
        "key_version":1,"mailbox_id":MAILBOX,"payload":sent["wire"]}))}))["wire"].clone();
    let inner = ok(json!({"operation":"open_envelope","state":bob.state,
        "body":body(json!({"mailbox_id":MAILBOX,"envelope":envelope}))}))["plaintext"]
        .clone();
    assert!(inner == sent["wire"]);
    // S3a: the receiver learns the binding from the opened message itself.
    let hint = ok(json!({"operation":"wire_routing","wire":inner}));
    assert!(hint.as_object().unwrap().len() == 2);
    let routed: Value = hint["effective_binding"].clone();
    assert!(routed["logical_id"] == json!(vec![9u8; 16]) && routed["group_id"] == json!(group));
    rejected(json!({"operation":"wire_routing","wire":inner,"state":bob.state}));
    rejected(json!({"operation":"wire_routing","wire":inner,"binding":route(9)}));
    rejected(json!({"operation":"wire_routing","body":[1]}));
    assert!(rejected(json!({"operation":"wire_routing","wire":[1,2,3]})) == 1);
    let received =
        ok(json!({"operation":"receive_bound","state":bob.state,"binding":routed,"wire":inner}));
    assert!(received["plaintext"] == json!(message));
    // Report tag: verified inside, returned for a later report, checkable with Alice's key.
    let as_bytes = |v: &Value| {
        v.as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_u64().unwrap() as u8)
            .collect::<Vec<u8>>()
    };
    let (nonce, signature) = (
        as_bytes(&received["report_nonce"]),
        as_bytes(&received["report_signature"]),
    );
    assert!(nonce.len() == 32 && signature.len() == 64);
    let binding: chrono_protocol_mls::binding::RoutingBinding =
        serde_json::from_value(routed.clone()).unwrap();
    chrono_protocol_mls::report_tag::verify(
        &as_bytes(&alice.key),
        &binding,
        &nonce,
        &message,
        &signature,
    )
    .unwrap();
    assert!(chrono_protocol_mls::report_tag::verify(
        &as_bytes(&bob.key),
        &binding,
        &nonce,
        &message,
        &signature
    )
    .is_err());
    assert!(chrono_protocol_mls::report_tag::verify(
        &as_bytes(&alice.key),
        &binding,
        &nonce,
        b"other",
        &signature
    )
    .is_err());
    // The sender's own send carries no tag fields in its response.
    assert!(sent.get("report_nonce").is_none());
    rejected(
        json!({"operation":"receive_bound","state":bob.state,"binding":route(10),"wire":inner}),
    );
}
