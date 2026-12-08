/*
 * chrono-protocol
 * history_roster_restore_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

#[path = "support/sigpipe.rs"]
mod sigpipe;
use chrono_protocol_media::{
    history_archive::{HistoryMessage, HistorySink},
    history_roster_archive::{self as roster, HistoryConversation},
    restore::{self, HistoryStagingSink},
    *,
};
use std::sync::atomic::{AtomicBool, Ordering};
fn plain() -> Vec<u8> {
    let mut builder = roster::Builder::new(Vec::new(), 1, 1, 0).unwrap();
    builder
        .conversation(&HistoryConversation {
            version: 1,
            thread_id: "old:123".into(),
            peer_user_id: Some("peer".into()),
            connection_id: None,
            display_name: "Public dummy".into(),
            avatar_asset_reference: None,
            relationship: 0,
            archived_status: 4,
            created_at_utc_micros: None,
        })
        .unwrap();
    let mut message = HistoryMessage::default();
    message.version = 1;
    message.thread_id = "old:123".into();
    message.message_id = "message:456".into();
    message.sender_state = 1;
    message.sender_user_id = Some("peer".into());
    message.body = Some("public dummy".into());
    message.message_kind = 1;
    message.protection = 3;
    message.delivery = 1;
    builder.message(&message).unwrap();
    builder.finish().unwrap()
}
struct Sink<'a> {
    cancel: &'a AtomicBool,
    cancel_at_roster: bool,
    events: Vec<u8>,
}
impl HistorySink for Sink<'_> {
    fn message(&mut self, _: &HistoryMessage) -> Result<()> {
        self.events.push(1);
        Ok(())
    }
}
impl roster::HistorySink for Sink<'_> {
    fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
        self.events.push(7);
        if self.cancel_at_roster {
            self.cancel.store(true, Ordering::Release);
        }
        Ok(())
    }
}
impl HistoryStagingSink for Sink<'_> {
    fn begin(&mut self) -> Result<()> {
        self.events.push(0);
        Ok(())
    }
    fn commit(&mut self, _: &chrono_protocol_media::history_archive::Counts) -> Result<()> {
        self.events.push(5);
        Ok(())
    }
    fn abort(&mut self) {
        self.events.push(6);
    }
}
#[test]
fn roster_and_history_share_one_authenticated_activation_and_wrong_digest_aborts() {
    let plain = plain();
    let mut binding = Binding([3; 65]);
    binding.0[0] = 3;
    let key = [7; 32];
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &key,
        &binding,
        Purpose::Archive,
        plain.len() as u64,
    )
    .unwrap();
    for wrong in [false, true] {
        let flag = AtomicBool::new(false);
        let mut sink = Sink {
            cancel: &flag,
            cancel_at_roster: false,
            events: Vec::new(),
        };
        let mut digest = ciphertext_digest(cipher.as_slice()).unwrap();
        if wrong {
            digest[0] ^= 1;
        }
        let result = restore::restore_roster_history_stream(
            cipher.as_slice(),
            &mut sink,
            &key,
            &binding,
            plain.len() as u64,
            &digest,
            &flag,
            "owner",
        );
        assert_eq!(result.is_ok(), !wrong);
        if wrong {
            assert!(!sink.events.contains(&5));
            assert_eq!(sink.events.last(), Some(&6));
        } else {
            assert_eq!(sink.events, [0, 7, 1, 5]);
        }
    }
}
#[test]
fn cancellation_after_roster_never_publishes_partial_conversation() {
    if !sigpipe::child_case("cancellation_after_roster_never_publishes_partial_conversation") {
        return;
    }
    let plain = plain();
    let binding = Binding([3; 65]);
    let key = [7; 32];
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &key,
        &binding,
        Purpose::Archive,
        plain.len() as u64,
    )
    .unwrap();
    let flag = AtomicBool::new(false);
    let mut sink = Sink {
        cancel: &flag,
        cancel_at_roster: true,
        events: Vec::new(),
    };
    assert!(restore::restore_roster_history_stream(
        cipher.as_slice(),
        &mut sink,
        &key,
        &binding,
        plain.len() as u64,
        &ciphertext_digest(cipher.as_slice()).unwrap(),
        &flag,
        "owner"
    )
    .is_err());
    assert!(!sink.events.contains(&5));
    assert_eq!(sink.events.last(), Some(&6));
}

#[repr(C)]
struct Buffer {
    ptr: *mut u8,
    len: usize,
    status: i32,
}
unsafe extern "C" {
    fn st_e2ee_history_roster_transcode(mode: u8, input: *const u8, len: usize) -> Buffer;
    fn st_e2ee_history_free(value: Buffer);
    fn st_e2ee_history05_restore_staged(
        key: *const u8,
        binding: *const u8,
        input: *const u8,
        len: usize,
        total: u64,
        digest: *const u8,
        owner: *const u8,
        owner_len: usize,
        event: extern "C" fn(u8, *const u8, usize, *mut std::ffi::c_void) -> i32,
        cancel: extern "C" fn(*mut std::ffi::c_void) -> u8,
        context: *mut std::ffi::c_void,
    ) -> i32;
}
extern "C" fn callback(
    kind: u8,
    bytes: *const u8,
    len: usize,
    context: *mut std::ffi::c_void,
) -> i32 {
    let events = unsafe { &mut *context.cast::<Vec<u8>>() };
    events.push(kind);
    if kind == 7 {
        if bytes.is_null() || len > roster::MAX_CONVERSATION_RECORD {
            return 3;
        }
        if HistoryConversation::decode_canonical(unsafe { std::slice::from_raw_parts(bytes, len) })
            .is_err()
        {
            return 3;
        }
    }
    0
}
extern "C" fn no_cancel(_: *mut std::ffi::c_void) -> u8 {
    0
}
#[test]
fn strict05_c_entry_delivers_roster_before_messages_and_rejects_wrong_digest() {
    use std::{
        io::Write,
        os::unix::{
            ffi::OsStrExt,
            fs::{OpenOptionsExt, PermissionsExt},
        },
    };
    static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    struct Directory(std::path::PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let directory = Directory(std::env::temp_dir().canonicalize().unwrap().join(format!(
        "safetap-e2ee-roster05-ffi-{}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    )));
    std::fs::create_dir(&directory.0).unwrap();
    std::fs::set_permissions(&directory.0, std::fs::Permissions::from_mode(0o700)).unwrap();
    let plain = plain();
    let binding = Binding([3; 65]);
    let key = [7; 32];
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &key,
        &binding,
        Purpose::Archive,
        plain.len() as u64,
    )
    .unwrap();
    let input = directory.0.join("public-dummy.cipher");
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&input)
        .unwrap();
    file.write_all(&cipher).unwrap();
    file.sync_all().unwrap();
    let path = input.as_os_str().as_bytes();
    let owner = b"owner";
    for wrong in [false, true] {
        let mut digest = ciphertext_digest(cipher.as_slice()).unwrap();
        if wrong {
            digest[0] ^= 1;
        }
        let mut events: Vec<u8> = Vec::new();
        let status = unsafe {
            st_e2ee_history05_restore_staged(
                key.as_ptr(),
                binding.0.as_ptr(),
                path.as_ptr(),
                path.len(),
                plain.len() as u64,
                digest.as_ptr(),
                owner.as_ptr(),
                owner.len(),
                callback,
                no_cancel,
                (&mut events as *mut Vec<u8>).cast(),
            )
        };
        assert_eq!(status, if wrong { 2 } else { 0 });
        if wrong {
            assert!(!events.contains(&5));
            assert_eq!(events.last(), Some(&6));
        } else {
            assert_eq!(events, [0, 7, 1, 5]);
        }
    }
}
#[test]
fn roster_platform_bridge_uses_exact_shared_canonical_schema_and_owned_free() {
    use prost::Message;
    let value = HistoryConversation {
        version: 1,
        thread_id: "123".into(),
        peer_user_id: None,
        connection_id: None,
        display_name: "Public dummy".into(),
        avatar_asset_reference: None,
        relationship: 0,
        archived_status: 4,
        created_at_utc_micros: None,
    };
    let bytes = value.encode_to_vec();
    let json = unsafe { st_e2ee_history_roster_transcode(0, bytes.as_ptr(), bytes.len()) };
    assert_eq!(json.status, 0);
    let encoded = unsafe { st_e2ee_history_roster_transcode(1, json.ptr, json.len) };
    assert_eq!(encoded.status, 0);
    assert_eq!(
        unsafe { std::slice::from_raw_parts(encoded.ptr, encoded.len) },
        bytes
    );
    unsafe {
        st_e2ee_history_free(encoded);
        st_e2ee_history_free(json);
    }
}
