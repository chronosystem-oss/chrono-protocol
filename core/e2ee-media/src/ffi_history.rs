/*
 * chrono-protocol
 * ffi_history.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Canonical private history bridge for platform Codable adapters.
use crate::ffi::Status;
use chrono_protocol_codec::history::HistoryMessage;
use prost::Message;
#[repr(C)]
pub struct HistoryBuffer {
    pub ptr: *mut u8,
    pub len: usize,
    pub status: i32,
}
fn buffer(bytes: Vec<u8>, status: i32) -> HistoryBuffer {
    if status != Status::Ok.code() {
        return HistoryBuffer {
            ptr: std::ptr::null_mut(),
            len: 0,
            status,
        };
    }
    let mut bytes = bytes.into_boxed_slice();
    let result = HistoryBuffer {
        ptr: bytes.as_mut_ptr(),
        len: bytes.len(),
        status,
    };
    std::mem::forget(bytes);
    result
}
/// # Safety
/// Input range remains readable until return. output is private metadata,
/// returned once unchanged to st_e2ee_history_free; never log it. mode0 PB→JSON,
/// mode1 JSON→PB. This validates schema, not archive authentication or ownership.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_history_transcode(
    mode: u8,
    input: *const u8,
    len: usize,
) -> HistoryBuffer {
    // SAFETY: the documented borrowed input range is forwarded unchanged.
    unsafe { transcode(false, mode, input, len) }
}
/// # Safety
/// Same input/output ownership as history transcode; private archive roster only.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_history_roster_transcode(
    mode: u8,
    input: *const u8,
    len: usize,
) -> HistoryBuffer {
    // SAFETY: the documented borrowed input range is forwarded unchanged.
    unsafe { transcode(true, mode, input, len) }
}
unsafe fn transcode(roster: bool, mode: u8, input: *const u8, len: usize) -> HistoryBuffer {
    if mode > 1 || input.is_null() || len == 0 || len > 128 * 1024 {
        return buffer(Vec::new(), Status::Input.code());
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: caller guarantees live readable range; bounded length above.
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        if roster {
            use chrono_protocol_codec::history_roster::HistoryConversation;
            let value = if mode == 0 {
                HistoryConversation::decode_canonical(bytes).map_err(|_| ())?
            } else {
                serde_json::from_slice::<HistoryConversation>(bytes).map_err(|_| ())?
            };
            value.validate().map_err(|_| ())?;
            return if mode == 0 {
                crate::sensitive_json::encode(&value, usize::MAX).map_err(|_| ())
            } else {
                Ok(value.encode_to_vec())
            };
        }
        let history = if mode == 0 {
            HistoryMessage::decode_canonical(bytes).map_err(|_| ())?
        } else {
            serde_json::from_slice::<HistoryMessage>(bytes).map_err(|_| ())?
        };
        history.validate().map_err(|_| ())?;
        if mode == 0 {
            crate::sensitive_json::encode(&history, usize::MAX).map_err(|_| ())
        } else {
            Ok(history.encode_to_vec())
        }
    });
    match result {
        Ok(Ok(bytes)) => buffer(bytes, Status::Ok.code()),
        // A rejected value and a caught panic both report 2 (since 1.0.0-rc.1).
        Ok(Err(())) | Err(_) => buffer(Vec::new(), Status::Rejected.code()),
    }
}
/// # Safety
/// Original live result returned exactly once, unchanged; no child references.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_history_free(value: HistoryBuffer) {
    if value.ptr.is_null() {
        return;
    }
    // SAFETY: caller returns the exact Box allocation created above once.
    let mut bytes =
        unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(value.ptr, value.len)) };
    crate::sodium::wipe(&mut bytes);
}

/// # Safety
/// Private JSON array range readable until return; no logging. Uses the same
/// shared manifest/set validator as live MLS and archive04; no policy fork.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_attachments_verify_json(input: *const u8, len: usize) -> i32 {
    if input.is_null() || len == 0 || len > 128 * 1024 {
        return Status::Input.code();
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: live input range is caller's contract; bounded above.
        let input = unsafe { std::slice::from_raw_parts(input, len) };
        let manifests: Vec<chrono_protocol_codec::AttachmentManifest> =
            serde_json::from_slice(input).map_err(|_| ())?;
        chrono_protocol_codec::validate_attachments(&manifests).map_err(|_| ())
    });
    if matches!(result, Ok(Ok(()))) {
        Status::Ok.code()
    } else {
        Status::Rejected.code()
    }
}
