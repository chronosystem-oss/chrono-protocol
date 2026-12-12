/*
 * chrono-protocol
 * lib.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Browser bridge over the same MLS evaluator. Caller owns secret output copies.
use chrono_protocol_mls_ffi::{
    st_mls_evaluate_separate, st_mls_free_separate, MAX_REQUEST, MAX_STATE,
};
use wasm_bindgen::prelude::*;
use zeroize::Zeroizing;

/// Worker-only synchronous evaluation. Results remain provisional until the host
/// atomically persists owner-bound state/history/outbox with revision checks.
#[wasm_bindgen(js_name = evaluateSeparate)]
pub fn evaluate_separate(metadata: Vec<u8>, state: Vec<u8>) -> Result<js_sys::Array, JsValue> {
    let metadata = Zeroizing::new(metadata);
    let state = Zeroizing::new(state);
    // The Rust FFI bounds, checked before parsing. The JS wrapper checks the same
    // values before wasm-bindgen makes its input copies. Native ABI performs full validation.
    if metadata.is_empty() || metadata.len() > MAX_REQUEST || state.len() > MAX_STATE {
        return Err(JsValue::from_str("invalid input bounds"));
    }
    // SAFETY: these immutable slices remain live until the synchronous call returns.
    let result = unsafe {
        st_mls_evaluate_separate(
            metadata.as_ptr(),
            metadata.len(),
            state.as_ptr(),
            state.len(),
        )
    };
    let output = js_sys::Array::new();
    // SAFETY: both exact native allocations are copied, then released once below.
    unsafe {
        output.push(&js_sys::Uint8Array::from(std::slice::from_raw_parts(
            result.response.ptr,
            result.response.len,
        )));
        output.push(&js_sys::Uint8Array::from(std::slice::from_raw_parts(
            result.state.ptr,
            result.state.len,
        )));
        st_mls_free_separate(result);
    }
    Ok(output)
}
