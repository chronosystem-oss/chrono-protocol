/*
 * chrono-protocol
 * borrowed_state.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Owned dummy data only; no snapshots, signatures or plaintext in diagnostics.
use chrono_protocol_mls::{binding::CredentialBinding, Snapshot};
use chrono_protocol_mls_ffi::{
    st_mls_evaluate, st_mls_evaluate_separate, st_mls_free, st_mls_free_separate, StMlsEvaluation,
    MAX_STATE,
};
use serde_json::{json, Value};
use zeroize::Zeroizing;
struct Output(StMlsEvaluation);
impl Output {
    fn response(&self) -> Value {
        // SAFETY: this owned output has not yet been returned to the library.
        serde_json::from_slice(unsafe {
            std::slice::from_raw_parts(self.0.response.ptr, self.0.response.len)
        })
        .unwrap()
    }
    fn state(&self) -> Zeroizing<Vec<u8>> {
        // SAFETY: the copy owns bytes before this output's single parent free.
        Zeroizing::new(
            unsafe { std::slice::from_raw_parts(self.0.state.ptr, self.0.state.len) }.to_vec(),
        )
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        // SAFETY: move the original children out; this parent is freed once.
        let value = std::mem::replace(
            &mut self.0,
            StMlsEvaluation {
                response: chrono_protocol_mls_ffi::StMlsBuffer {
                    ptr: std::ptr::null_mut(),
                    len: 0,
                },
                state: chrono_protocol_mls_ffi::StMlsBuffer {
                    ptr: std::ptr::null_mut(),
                    len: 0,
                },
            },
        );
        unsafe { st_mls_free_separate(value) };
    }
}
fn separate(metadata: &[u8], state: &[u8]) -> Output {
    // SAFETY: both exact ranges stay live and immutable until synchronous return.
    Output(unsafe {
        st_mls_evaluate_separate(
            metadata.as_ptr(),
            metadata.len(),
            state.as_ptr(),
            state.len(),
        )
    })
}
fn legacy(value: Value) -> Value {
    let input = Zeroizing::new(serde_json::to_vec(&value).unwrap());
    // SAFETY: input is live through call, original result copied then freed once.
    let output = unsafe { st_mls_evaluate(input.as_ptr(), input.len()) };
    let result =
        serde_json::from_slice(unsafe { std::slice::from_raw_parts(output.ptr, output.len) })
            .unwrap();
    unsafe { st_mls_free(output) };
    result
}
fn formal_state() -> Snapshot {
    let credential = CredentialBinding {
        environment: 1,
        account: [1; 16],
        device: [2; 16],
        identity_epoch: 1,
    }
    .encode()
    .unwrap();
    Snapshot::bootstrap(&credential).unwrap()
}
#[test]
fn json_and_compact_sidecars_match_legacy_identity_without_mutating_input() {
    let state = formal_state();
    for bytes in [
        state.encode_secret().unwrap(),
        state.encode_compact_secret().unwrap(),
    ] {
        let bytes = Zeroizing::new(bytes);
        let before = Zeroizing::new(bytes.to_vec());
        let expected = legacy(json!({"operation":"public_identity","state":bytes.as_slice()}));
        let actual = separate(br#"{"operation":"public_identity"}"#, &bytes);
        assert!(actual.response() == expected && actual.0.state.len == 0);
        assert!(bytes.as_slice() == before.as_slice());
    }
}
#[test]
fn returned_state_is_owned_and_remains_valid_after_caller_input_drops() {
    let output = {
        let state = Zeroizing::new(formal_state().encode_secret().unwrap());
        let before = Zeroizing::new(state.to_vec());
        let output = separate(br#"{"operation":"key_package"}"#, &state);
        assert!(output.response()["status"] == 0 && output.0.state.len > 0);
        assert!(output.0.state.ptr.cast_const() != state.as_ptr());
        assert!(state.as_slice() == before.as_slice());
        output
    };
    let next = output.state();
    drop(output);
    assert!(Snapshot::decode_secret(&next).is_ok());
    assert!(separate(br#"{"operation":"public_identity"}"#, &next).response()["status"] == 0);
}
#[test]
fn forbidden_state_keys_unknown_fields_and_operation_masks_fail_closed() {
    let state = Zeroizing::new(formal_state().encode_secret().unwrap());
    let before = Zeroizing::new(state.to_vec());
    for metadata in [
        br#"{"operation":"inspect_groups","state":null}"#.as_slice(),
        br#"{"operation":"inspect_groups","state":[]}"#,
        br#"{"operation":"inspect_groups","state":null,"state":[1]}"#,
        br#"{"operation":"inspect_groups","\u0073tate":null}"#,
        br#"{"state":[1],"operation":"inspect_groups"}"#,
        br#"{"state":null,"operation":"inspect_groups"}"#,
        br#"{"operation":"inspect_groups","state":{}}"#,
        br#"["operation","inspect_groups"]"#,
        br#""inspect_groups""#,
        br#"{"operation":"inspect_groups""#,
        br#"{"operation":"inspect_groups"} {}"#,
        br#"[null,null,"inspect_groups",null,null,null,null,null,null,null,null,null,null,null,null]"#,
        br#"[null,null,"inspect_groups"]"#,
        br#"{"operation":"inspect_groups","unexpected":1}"#,
        br#"{"operation":"inspect_groups","body":[1]}"#,
        br#"{"operation":"bootstrap_bound","identity":[1]}"#,
        br#"{"operation":"key_change_roster","body":[]}"#,
        br#"{"operation":"group_send_bound","body":[256]}"#,
        br#"{"operation":"unknown"}"#,
    ] {
        let output = separate(metadata, &state);
        assert!(output.response() == json!({"status":1}) && output.0.state.len == 0);
        assert!(state.as_slice() == before.as_slice());
    }
    assert!(separate(br#"{"operation":"inspect_groups"}"#, &[]).response() == json!({"status":1}));
    let too_large = vec![0u8; MAX_STATE + 1];
    assert!(
        separate(br#"{"operation":"inspect_groups"}"#, &too_large).response()
            == json!({"status":1})
    );
}
#[test]
fn mixed_abi_real_crypto_tamper_and_retry_preserve_borrowed_snapshot() {
    let a = legacy(json!({"operation":"bootstrap","identity":[65]}));
    let b = legacy(json!({"operation":"bootstrap","identity":[66]}));
    let kp = legacy(json!({"operation":"key_package","state":b["state"]}));
    let open = legacy(
        json!({"operation":"open","state":a["state"],"group_id":[71],"peer_identity":[66],"key_package":kp["wire"]}),
    );
    let merged = legacy(json!({"operation":"merge","state":open["state"]}));
    let joined = legacy(
        json!({"operation":"join","state":kp["state"],"group_id":[71],"peer_identity":[65],"welcome":open["welcome"]}),
    );
    let sender: Vec<u8> = serde_json::from_value(merged["state"].clone()).unwrap();
    let sender = Zeroizing::new(sender);
    let peer: Vec<u8> = serde_json::from_value(joined["state"].clone()).unwrap();
    let peer = Zeroizing::new(peer);
    let sent = separate(br#"{"operation":"send","body":[80,79,67]}"#, &sender).response();
    assert!(sent["status"] == 0);
    let wire: Vec<u8> = serde_json::from_value(sent["wire"].clone()).unwrap();
    let mut damaged = wire.clone();
    let last = damaged.len() - 1;
    damaged[last] ^= 1;
    let before = Zeroizing::new(peer.to_vec());
    let bad = serde_json::to_vec(&json!({"operation":"receive","wire":damaged})).unwrap();
    let rejected = separate(&bad, &peer);
    assert!(
        rejected.response()["status"] != 0
            && rejected.response().as_object().unwrap().len() == 1
            && rejected.0.state.len == 0
    );
    assert!(peer.as_slice() == before.as_slice());
    let metadata = serde_json::to_vec(&json!({"operation":"receive","wire":wire})).unwrap();
    let accepted = separate(&metadata, &peer);
    assert!(accepted.response()["plaintext"] == json!([80, 79, 67]));
    assert!(peer.as_slice() == before.as_slice());
    let replay = separate(&metadata, &accepted.state());
    assert!(replay.response()["status"] != 0 && replay.0.state.len == 0);
}
#[test]
fn legacy_entry_still_treats_a_null_state_as_absent() {
    let state = Zeroizing::new(formal_state().encode_secret().unwrap());
    for operation in ["bootstrap", "inspect_groups", "public_identity"] {
        let absent = legacy(json!({"operation":operation,"identity":[1]}));
        let null = legacy(json!({"operation":operation,"identity":[1],"state":null}));
        assert_eq!(absent["status"], null["status"], "{operation}");
    }
    let with_state = legacy(json!({"operation":"public_identity","state":state.as_slice()}));
    assert_eq!(with_state["status"], 0);
    let separate_ok = separate(br#"{"operation":"public_identity"}"#, &state);
    assert_eq!(separate_ok.response()["status"], 0);
}
