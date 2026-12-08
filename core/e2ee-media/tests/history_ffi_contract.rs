/*
 * chrono-protocol
 * history_ffi_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use prost::Message;
#[path = "support/history_fixture.rs"]
mod history_fixture;
use chrono_protocol_media::{archive_key, Binding};
use chrono_protocol_codec::{
    history::{Delivery, HistoryMessage, MessageKind, Protection, SenderState},
    AttachmentManifest,
};
use std::{
    ffi::c_void,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
#[repr(C)]
struct Buffer {
    ptr: *mut u8,
    len: usize,
    status: i32,
}
unsafe extern "C" {
    fn st_e2ee_history_transcode(mode: u8, input: *const u8, len: usize) -> Buffer;
    fn st_e2ee_history_free(value: Buffer);
    fn st_e2ee_attachments_verify_json(input: *const u8, len: usize) -> i32;
    fn st_e2ee_history_restore_staged(
        key: *const u8,
        binding: *const u8,
        input: *const u8,
        len: usize,
        total: u64,
        digest: *const u8,
        owner: *const u8,
        owner_len: usize,
        event: Option<extern "C" fn(u8, *const u8, usize, *mut c_void) -> i32>,
        cancel: Option<extern "C" fn(*mut c_void) -> u8>,
        context: *mut c_void,
    ) -> i32;
}
fn message() -> HistoryMessage {
    let mut h = HistoryMessage::default();
    h.version = 1;
    h.thread_id = "123".into();
    h.message_id = "456".into();
    h.sender_state = SenderState::Unknown as i32;
    h.message_kind = MessageKind::Text as i32;
    h.protection = Protection::LegacyServer as i32;
    h.delivery = Delivery::Sent as i32;
    h.body = Some("dummy".into());
    h
}
fn transcode(mode: u8, input: &[u8]) -> (i32, Vec<u8>) {
    // SAFETY: borrowed bytes live synchronously; output copied before one exact free.
    let buffer = unsafe { st_e2ee_history_transcode(mode, input.as_ptr(), input.len()) };
    let status = buffer.status;
    let result = if buffer.ptr.is_null() {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(buffer.ptr, buffer.len) }.to_vec()
    };
    unsafe { st_e2ee_history_free(buffer) };
    (status, result)
}
#[test]
fn private_json_bridge_roundtrip_and_rejection_ownership() {
    let h = message();
    let pb = h.encode_to_vec();
    let (status, mut json) = transcode(0, &pb);
    assert_eq!(status, 0);
    let (status, back) = transcode(1, &json);
    assert_eq!(status, 0);
    assert!(pb == back);
    json.fill(0);
    assert_eq!(transcode(0, b"bad").0, 2);
    assert_eq!(transcode(1, b"{\"unknown\":true}").0, 2);
    assert_eq!(transcode(1, &vec![0; 128 * 1024 + 1]).0, 1);
}
#[test]
fn manifest_ffi_uses_shared_live_set_policy() {
    let mut item = AttachmentManifest {
        blob_id: vec![1; 16],
        representation_id: vec![2; 16],
        content_key: vec![3; 32],
        cipher_sha256: vec![4; 32],
        plaintext_length: 1,
        file_name: "dummy.bin".into(),
        mime_type: "application/octet-stream".into(),
        width: 0,
        height: 0,
        duration_ms: 0,
        format_version: 1,
        thumbnail: None,
    };
    for valid in [true, false] {
        if !valid {
            item.file_name = "../bad".into();
        }
        let mut bytes = serde_json::to_vec(&vec![item.clone()]).unwrap();
        let status = unsafe { st_e2ee_attachments_verify_json(bytes.as_ptr(), bytes.len()) };
        assert_eq!(status, if valid { 0 } else { 2 });
        bytes.fill(0);
    }
    item.file_name = "dummy.bin".into();
    let mut bytes = serde_json::to_vec(&vec![item; 7]).unwrap();
    assert_eq!(
        unsafe { st_e2ee_attachments_verify_json(bytes.as_ptr(), bytes.len()) },
        2
    );
    bytes.fill(0);
}
struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn fixture() -> Fixture {
    static N: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "safetap-e2ee-history04-ffi-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
    history_fixture::write(&path).unwrap();
    Fixture(path)
}
#[derive(Default)]
struct Context {
    events: Vec<u8>,
    cancel: bool,
    cancel_after_message: bool,
    messages: usize,
    chunks: usize,
}
extern "C" fn event(kind: u8, bytes: *const u8, len: usize, context: *mut c_void) -> i32 {
    let c = unsafe { &mut *context.cast::<Context>() };
    c.events.push(kind);
    if kind == 1 {
        if bytes.is_null() || len > 32768 {
            return 3;
        }
        let data = unsafe { std::slice::from_raw_parts(bytes, len) };
        if HistoryMessage::decode_canonical(data).is_err() {
            return 3;
        }
        c.messages += 1;
        if c.cancel_after_message {
            c.cancel = true;
        }
    }
    if kind == 3 {
        if bytes.is_null() || len > 8192 {
            return 3;
        }
        c.chunks += 1;
    }
    0
}
extern "C" fn cancel(context: *mut c_void) -> u8 {
    unsafe { (&*context.cast::<Context>()).cancel as u8 }
}
fn restore(f: &Fixture, c: &mut Context, bad_digest: bool) -> i32 {
    let path = f.0.join("history.cipher");
    let path = path.to_str().unwrap().as_bytes();
    let mut digest = std::fs::read(f.0.join("history.digest")).unwrap();
    if bad_digest {
        digest[0] ^= 1;
    }
    let total = u64::from_be_bytes(
        std::fs::read(f.0.join("history.length"))
            .unwrap()
            .try_into()
            .unwrap(),
    );
    let mut binding = Binding([0x33; 65]);
    binding.0[0] = 3;
    let key = archive_key(&[0x55; 32]).unwrap();
    let owner = b"11111111111111111111111111111111";
    unsafe {
        st_e2ee_history_restore_staged(
            key.as_ptr(),
            binding.0.as_ptr(),
            path.as_ptr(),
            path.len(),
            total,
            digest.as_ptr(),
            owner.as_ptr(),
            owner.len(),
            Some(event),
            Some(cancel),
            (c as *mut Context).cast(),
        )
    }
}
#[test]
fn staged_history_c_callbacks_commit_only_after_all_authenticated_files() {
    let f = fixture();
    let mut c = Context::default();
    assert_eq!(restore(&f, &mut c, false), 0);
    assert_eq!(c.events.first(), Some(&0));
    assert_eq!(c.events.last(), Some(&5));
    assert!(!c.events.contains(&6));
    assert_eq!(c.messages, 3);
    assert_eq!(c.events.iter().filter(|v| **v == 2).count(), 3);
    assert_eq!(c.events.iter().filter(|v| **v == 4).count(), 3);
    assert!(c.chunks > 0);
    assert_eq!(std::fs::read_dir(&f.0).unwrap().count(), 3);
}
#[test]
fn staged_history_wrong_outer_digest_or_cancel_aborts_without_commit() {
    for bad_digest in [true, false] {
        let f = fixture();
        let mut c = Context {
            cancel_after_message: !bad_digest,
            ..Default::default()
        };
        assert_eq!(
            restore(&f, &mut c, bad_digest),
            if bad_digest { 2 } else { 6 }
        );
        assert_eq!(c.events.last(), Some(&6));
        assert!(!c.events.contains(&5));
    }
}
