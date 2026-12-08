/*
 * chrono-protocol
 * payload_encoding.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! C ABI payload preservation, no plaintext/key values printed on failure.
use chrono_protocol_mls_ffi::{st_mls_evaluate, st_mls_free};
use serde_json::{json, Value};
use zeroize::Zeroize;

fn call(value: Value) -> Value {
    let mut encoded = serde_json::to_vec(&value).unwrap();
    // SAFETY: borrowed allocation remains live for the synchronous call.
    let buffer = unsafe { st_mls_evaluate(encoded.as_ptr(), encoded.len()) };
    // SAFETY: output is an exact live buffer returned by this library.
    let result =
        serde_json::from_slice(unsafe { std::slice::from_raw_parts(buffer.ptr, buffer.len) })
            .unwrap();
    // SAFETY: no borrowed output remains, and it is freed once unchanged.
    unsafe { st_mls_free(buffer) };
    encoded.zeroize();
    result
}

fn success(result: Value) -> Value {
    assert_eq!(result["status"], 0);
    result
}

#[test]
fn multilingual_opaque_bytes_empty_and_budget_boundary_survive_c_abi() {
    let a = success(call(json!({"operation":"bootstrap","identity":[65]})));
    let b = success(call(json!({"operation":"bootstrap","identity":[66]})));
    let kp = success(call(json!({"operation":"key_package","state":b["state"]})));
    let opened = success(call(json!({"operation":"open","state":a["state"],
        "group_id":[71],"peer_identity":[66],"key_package":kp["wire"]})));
    let mut b = success(call(json!({"operation":"join","state":kp["state"],
        "group_id":[71],"peer_identity":[65],"welcome":opened["welcome"]})));
    let mut a = success(call(json!({"operation":"merge","state":opened["state"]})));
    let rejected = call(json!({"operation":"send","state":a["state"],"body":vec![0_u8;65_537]}));
    assert!(rejected == json!({"status":1}));
    let cases = [
        Vec::new(),
        "ありがとう！🙂 مرحبًا Français 简体中文 繁體中文"
            .as_bytes()
            .to_vec(),
        (0_u8..=255).collect(),
        vec![0_u8; 65_536],
    ];
    for body in cases {
        a = success(call(
            json!({"operation":"send","state":a["state"],"body":body}),
        ));
        b = success(call(
            json!({"operation":"receive","state":b["state"],"wire":a["wire"]}),
        ));
        assert!(b["plaintext"] == json!(body));
    }
}
