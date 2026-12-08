/*
 * chrono-protocol
 * safety_number.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/06.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! safety_number / verify_safety_qr through the C ABI, with owned dummy keys only.
use chrono_protocol_mls_ffi::{st_mls_evaluate_separate, st_mls_free_separate};
use serde_json::{json, Value};

fn call(metadata: &Value) -> Value {
    let bytes = serde_json::to_vec(metadata).unwrap();
    // SAFETY: the metadata buffer outlives the call; no state is passed.
    let output =
        unsafe { st_mls_evaluate_separate(bytes.as_ptr(), bytes.len(), std::ptr::null(), 0) };
    // SAFETY: the response is read once before the single parent free.
    let response = serde_json::from_slice(unsafe {
        std::slice::from_raw_parts(output.response.ptr, output.response.len)
    })
    .unwrap();
    assert_eq!(output.state.len, 0, "stateless operations return no state");
    unsafe { st_mls_free_separate(output) };
    response
}

fn body(local: (u8, u8), peer: (u8, u8), scanned: Option<Vec<u8>>) -> Vec<u8> {
    let mut input = json!({
        "version": 1,
        "local": {"id": vec![local.0; 16], "keys": [vec![local.1; 32]]},
        "peer": {"id": vec![peer.0; 16], "keys": [vec![peer.1; 32]]},
    });
    if let Some(scanned) = scanned {
        input["scanned"] = json!(scanned);
    }
    serde_json::to_vec(&input).unwrap()
}

fn bytes(value: &Value) -> Vec<u8> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap() as u8)
        .collect()
}

#[test]
fn safety_number_and_crossed_qr_through_the_c_abi() {
    let a = call(&json!({"operation": "safety_number", "body": body((1, 0xa1), (2, 0xb2), None)}));
    let b = call(&json!({"operation": "safety_number", "body": body((2, 0xb2), (1, 0xa1), None)}));
    assert_eq!(a["status"], 0);
    // Same independent vector as the library test (computed with Python hashlib).
    assert_eq!(
        String::from_utf8(bytes(&a["wire"])).unwrap(),
        "573646030463908150629827967561920193319764906707646436525132"
    );
    assert_eq!(a["wire"], b["wire"]);
    let b_qr = bytes(&b["authenticator"]);
    assert_eq!(b_qr.len(), 65);
    let matched = call(
        &json!({"operation": "verify_safety_qr", "body": body((1, 0xa1), (2, 0xb2), Some(b_qr))}),
    );
    assert_eq!(
        (matched["status"].clone(), bytes(&matched["wire"])),
        (json!(0), vec![1])
    );
    let own = bytes(&a["authenticator"]);
    let mismatch = call(
        &json!({"operation": "verify_safety_qr", "body": body((1, 0xa1), (2, 0xb2), Some(own))}),
    );
    assert_eq!(
        (mismatch["status"].clone(), bytes(&mismatch["wire"])),
        (json!(0), vec![0])
    );
}

#[test]
fn malformed_inputs_fail_closed_with_status_one() {
    for metadata in [
        json!({"operation": "safety_number", "body": []}),
        json!({"operation": "safety_number", "body": body((1, 1), (1, 2), None)}),
        json!({"operation": "verify_safety_qr", "body": body((1, 1), (2, 2), None)}),
        json!({"operation": "verify_safety_qr", "body": body((1, 1), (2, 2), Some(vec![1; 64]))}),
        json!({"operation": "safety_number"}),
        json!({"operation": "safety_number", "body": body((1, 1), (2, 2), None), "state": [1]}),
    ] {
        assert_eq!(
            call(&metadata),
            json!({"status": 1}),
            "{}",
            metadata["operation"]
        );
    }
}
