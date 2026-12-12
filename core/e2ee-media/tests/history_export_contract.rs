/*
 * chrono-protocol
 * history_export_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

#[path = "support/sigpipe.rs"]
mod sigpipe;
use chrono_protocol_codec::history::DraftAttachment;
use chrono_protocol_media::{
    archive::Presence,
    history_archive::{self, FileReference, HistoryMessage, Kind},
    history_export::{self as export, Layout, Source},
    history_roster_archive::{self as roster, HistoryConversation},
    *,
};
use std::{
    io::{Cursor, Read, Write},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
struct Snapshot {
    message: HistoryMessage,
    bytes: Cursor<Vec<u8>>,
    presence: Presence,
    reads: usize,
    cancel: Option<Arc<AtomicBool>>,
}
impl Snapshot {
    fn new() -> Self {
        let mut message = HistoryMessage::default();
        message.version = 1;
        message.thread_id = "old:thread".into();
        message.message_id = "old:message".into();
        message.sender_state = 1;
        message.sender_user_id = Some("owner".into());
        message.body = Some("public dummy".into());
        message.message_kind = 1;
        message.protection = 3;
        message.delivery = 2;
        message.draft_attachments = vec![DraftAttachment {
            local_attachment_id: "draft".into(),
            file_name: "dummy.bin".into(),
            mime_type: "application/octet-stream".into(),
            plaintext_length: 1_048_581,
            width: 0,
            height: 0,
        }];
        Self {
            message,
            bytes: Cursor::new(vec![0x44; 1_048_581]),
            presence: Presence::Included,
            reads: 0,
            cancel: None,
        }
    }
}
impl Source for Snapshot {
    fn conversation(&mut self, _: u32) -> Result<HistoryConversation> {
        Ok(HistoryConversation {
            version: 1,
            thread_id: "old:thread".into(),
            peer_user_id: None,
            connection_id: None,
            display_name: "Public dummy".into(),
            avatar_asset_reference: None,
            relationship: 0,
            archived_status: 4,
            created_at_utc_micros: None,
        })
    }
    fn message(&mut self, _: u32) -> Result<HistoryMessage> {
        Ok(self.message.clone())
    }
    fn file(&mut self, _: u32) -> Result<(FileReference, Presence)> {
        self.bytes.set_position(0);
        Ok((
            FileReference {
                thread_id: "old:thread".into(),
                message_id: "old:message".into(),
                kind: Kind::Draft,
                reference: b"draft".to_vec(),
            },
            self.presence,
        ))
    }
    fn read_file(&mut self, _: u32, output: &mut [u8]) -> std::io::Result<usize> {
        assert!(output.len() <= 8192);
        self.reads += 1;
        let n = self.bytes.read(output)?;
        if let Some(cancel) = &self.cancel {
            cancel.store(true, Ordering::Release);
        }
        Ok(n)
    }
}
fn layout() -> Layout {
    Layout {
        conversations: 1,
        messages: 1,
        files: 1,
    }
}
#[derive(Default)]
struct Sink {
    bytes: usize,
    conversations: usize,
    committed: bool,
    aborted: bool,
    bytes_before_abort: usize,
}
impl restore::HistoryStagingSink for Sink {
    fn begin(&mut self) -> Result<()> {
        Ok(())
    }
    fn commit(&mut self, _: &history_archive::Counts) -> Result<()> {
        self.committed = true;
        Ok(())
    }
    fn abort(&mut self) {
        self.bytes_before_abort = self.bytes;
        self.bytes = 0;
        self.aborted = true;
    }
}
impl history_archive::HistorySink for Sink {
    fn message(&mut self, _: &HistoryMessage) -> Result<()> {
        Ok(())
    }
    fn file_begin(&mut self, _: &FileReference, _: Presence, _: u64) -> Result<()> {
        Ok(())
    }
    fn file_chunk(&mut self, bytes: &[u8]) -> Result<()> {
        assert!(bytes.iter().all(|b| *b == 0x44));
        self.bytes += bytes.len();
        Ok(())
    }
    fn file_end(&mut self) -> Result<()> {
        Ok(())
    }
}
impl roster::HistorySink for Sink {
    fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
        self.conversations += 1;
        Ok(())
    }
}

#[test]
fn input_eio_during05_attachment_stays_io_and_aborts() {
    struct FailingInput<'a> {
        bytes: &'a [u8],
        remaining: usize,
        failed: bool,
    }
    impl Read for FailingInput<'_> {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            if self.remaining == 0 {
                self.failed = true;
                return Err(std::io::Error::from_raw_os_error(libc::EIO));
            }
            let length = out.len().min(self.remaining);
            let n = self.bytes.read(&mut out[..length])?;
            self.remaining -= n;
            Ok(n)
        }
    }
    let mut snapshot = Snapshot::new();
    let cancel = AtomicBool::new(false);
    let plan = export::measure(&mut snapshot, layout(), "owner", &cancel).unwrap();
    let cipher = export::seal_snapshot(
        &mut snapshot,
        Vec::new(),
        layout(),
        "owner",
        &plan,
        &[7; 32],
        &Binding([3; 65]),
        &cancel,
    )
    .unwrap();
    let digest = ciphertext_digest(cipher.as_slice()).unwrap();
    let mut source = FailingInput {
        bytes: &cipher,
        remaining: 44 + 21 + 1_048_576,
        failed: false,
    };
    let mut sink = Sink::default();
    let result = restore::restore_roster_history_stream(
        &mut source,
        &mut sink,
        &[7; 32],
        &Binding([3; 65]),
        plan.plaintext_length,
        &digest,
        &cancel,
        "owner",
    );
    assert!(source.failed, "must reach the injected input EIO");
    assert!(
        sink.bytes_before_abort > 0,
        "must fail inside the included attachment"
    );
    assert_eq!(sink.bytes, 0, "abort must discard staged contents");
    assert!(!sink.committed);
    assert!(sink.aborted);
    assert_eq!(result, Err(Error::Io));
}
#[test]
fn metadata_measure_then_bounded_seal_roundtrips_without_plain_archive_file() {
    let mut source = Snapshot::new();
    let cancel = AtomicBool::new(false);
    let measure = export::measure(&mut source, layout(), "owner", &cancel).unwrap();
    assert_eq!(source.reads, 0);
    let cipher = export::seal_snapshot(
        &mut source,
        Vec::new(),
        layout(),
        "owner",
        &measure,
        &[7; 32],
        &Binding([3; 65]),
        &cancel,
    )
    .unwrap();
    let mut plain = Vec::new();
    open(
        cipher.as_slice(),
        &mut plain,
        &[7; 32],
        &Binding([3; 65]),
        Purpose::Archive,
        measure.plaintext_length,
    )
    .unwrap();
    assert_eq!(plain.len() as u64, measure.plaintext_length);
    let mut sink = Sink::default();
    roster::parse_into(plain.as_slice(), &mut sink, "owner").unwrap();
    assert_eq!(sink.bytes, 1_048_581);
    assert_eq!(sink.conversations, 1);
    assert!(source.reads > 128);
    plain.fill(0);
}
#[test]
fn same_length_metadata_substitution_between_passes_rejects_export() {
    let mut source = Snapshot::new();
    let cancel = AtomicBool::new(false);
    let measure = export::measure(&mut source, layout(), "owner", &cancel).unwrap();
    source.message.body = Some("public other".into());
    assert!(export::seal_snapshot(
        &mut source,
        Vec::new(),
        layout(),
        "owner",
        &measure,
        &[7; 32],
        &Binding([3; 65]),
        &cancel
    )
    .is_err());
}
#[test]
fn missing_file_is_explicit_and_never_read_or_downloaded() {
    let mut source = Snapshot::new();
    source.presence = Presence::NotDownloaded;
    let cancel = AtomicBool::new(false);
    let measure = export::measure(&mut source, layout(), "owner", &cancel).unwrap();
    export::seal_snapshot(
        &mut source,
        Vec::new(),
        layout(),
        "owner",
        &measure,
        &[7; 32],
        &Binding([3; 65]),
        &cancel,
    )
    .unwrap();
    assert_eq!(source.reads, 0);
}
#[test]
fn cancellation_mid_file_unblocks_pipe_and_does_not_return_cipher_output() {
    if !sigpipe::child_case("cancellation_mid_file_unblocks_pipe_and_does_not_return_cipher_output")
    {
        return;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    let mut source = Snapshot::new();
    let measure = export::measure(&mut source, layout(), "owner", &cancel).unwrap();
    source.cancel = Some(cancel.clone());
    assert!(matches!(
        export::seal_snapshot(
            &mut source,
            Vec::new(),
            layout(),
            "owner",
            &measure,
            &[7; 32],
            &Binding([3; 65]),
            &cancel
        ),
        Err(Error::Cancelled)
    ));
}
struct Failure;
impl Write for Failure {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("dummy storage full"))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
#[test]
fn output_failure_unblocks_producer_and_wrong_draft_owner_rejects_before_io() {
    if !sigpipe::child_case(
        "output_failure_unblocks_producer_and_wrong_draft_owner_rejects_before_io",
    ) {
        return;
    }
    let mut source = Snapshot::new();
    let cancel = AtomicBool::new(false);
    assert!(export::measure(&mut source, layout(), "wrong-owner", &cancel).is_err());
    assert_eq!(source.reads, 0);
    let measure = export::measure(&mut source, layout(), "owner", &cancel).unwrap();
    assert!(export::seal_snapshot(
        &mut source,
        Failure,
        layout(),
        "owner",
        &measure,
        &[7; 32],
        &Binding([3; 65]),
        &cancel
    )
    .is_err());
}

#[repr(C)]
struct Plan {
    length: u64,
    digest: [u8; 32],
    status: i32,
}
unsafe extern "C" {
    fn st_e2ee_history05_measure(
        layout: Layout,
        owner: *const u8,
        owner_len: usize,
        metadata: extern "C" fn(u8, u32, *mut u8, usize, *mut usize, *mut std::ffi::c_void) -> i32,
        read: extern "C" fn(u32, *mut u8, usize, *mut usize, *mut std::ffi::c_void) -> i32,
        cancel: extern "C" fn(*mut std::ffi::c_void) -> u8,
        context: *mut std::ffi::c_void,
    ) -> Plan;
    fn st_e2ee_history05_seal(
        layout: Layout,
        owner: *const u8,
        owner_len: usize,
        plan: *const Plan,
        key: *const u8,
        binding: *const u8,
        output: *const u8,
        output_len: usize,
        metadata: extern "C" fn(u8, u32, *mut u8, usize, *mut usize, *mut std::ffi::c_void) -> i32,
        read: extern "C" fn(u32, *mut u8, usize, *mut usize, *mut std::ffi::c_void) -> i32,
        cancel: extern "C" fn(*mut std::ffi::c_void) -> u8,
        permit: extern "C" fn(*mut std::ffi::c_void) -> i32,
        context: *mut std::ffi::c_void,
        digest: *mut u8,
    ) -> i32;
}
struct Bridge {
    source: Snapshot,
    deny: bool,
    malformed_length: bool,
}
extern "C" fn metadata(
    kind: u8,
    index: u32,
    output: *mut u8,
    cap: usize,
    written: *mut usize,
    context: *mut std::ffi::c_void,
) -> i32 {
    use prost::Message;
    let c = unsafe { &mut *context.cast::<Bridge>() };
    if c.malformed_length {
        unsafe {
            *written = cap + 1;
        }
        return 0;
    }
    let result = (|| -> Result<Vec<u8>> {
        Ok(match kind {
            0 => c.source.conversation(index)?.encode_to_vec(),
            1 => c.source.message(index)?.encode_to_vec(),
            2 => {
                let (r, p) = c.source.file(index)?;
                serde_json::to_vec(&serde_json::json!({"thread_id":r.thread_id,"message_id":r.message_id,"kind":r.kind as u8,"reference":r.reference,"presence":p as u8})).map_err(|_|Error::Input)?
            }
            _ => return Err(Error::Input),
        })
    })();
    match result {
        Ok(mut bytes) if bytes.len() <= cap => {
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, bytes.len());
                *written = bytes.len();
            }
            bytes.fill(0);
            0
        }
        _ => 3,
    }
}
extern "C" fn file_read(
    index: u32,
    output: *mut u8,
    cap: usize,
    written: *mut usize,
    context: *mut std::ffi::c_void,
) -> i32 {
    let c = unsafe { &mut *context.cast::<Bridge>() };
    let bytes = unsafe { std::slice::from_raw_parts_mut(output, cap) };
    match c.source.read_file(index, bytes) {
        Ok(n) => {
            unsafe {
                *written = n;
            }
            0
        }
        Err(_) => 3,
    }
}
extern "C" fn cancelled(context: *mut std::ffi::c_void) -> u8 {
    let c = unsafe { &*context.cast::<Bridge>() };
    u8::from(
        c.source
            .cancel
            .as_ref()
            .is_some_and(|v| v.load(Ordering::Acquire)),
    )
}
extern "C" fn permitted(context: *mut std::ffi::c_void) -> i32 {
    let c = unsafe { &*context.cast::<Bridge>() };
    if c.deny {
        3
    } else {
        0
    }
}
struct Directory(std::path::PathBuf);
impl Directory {
    fn new() -> Self {
        use std::os::unix::fs::PermissionsExt;
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "safetap-e2ee-export05-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn c_measure(c: &mut Bridge) -> Plan {
    unsafe {
        st_e2ee_history05_measure(
            layout(),
            b"owner".as_ptr(),
            5,
            metadata,
            file_read,
            cancelled,
            (c as *mut Bridge).cast(),
        )
    }
}
fn c_seal(c: &mut Bridge, p: &Plan, path: &std::path::Path) -> i32 {
    use std::os::unix::ffi::OsStrExt;
    let bytes = path.as_os_str().as_bytes();
    unsafe {
        st_e2ee_history05_seal(
            layout(),
            b"owner".as_ptr(),
            5,
            p,
            [7; 32].as_ptr(),
            [3; 65].as_ptr(),
            bytes.as_ptr(),
            bytes.len(),
            metadata,
            file_read,
            cancelled,
            permitted,
            (c as *mut Bridge).cast(),
            [0; 32].as_mut_ptr(),
        )
    }
}
#[test]
fn c_export_publishes_only_verified_private_cipher_and_never_overwrites() {
    let dir = Directory::new();
    let path = dir.0.join("dummy.cipher");
    let mut c = Bridge {
        source: Snapshot::new(),
        deny: false,
        malformed_length: false,
    };
    let plan = c_measure(&mut c);
    assert_eq!(plan.status, 0);
    assert_eq!(c.source.reads, 0);
    assert_eq!(c_seal(&mut c, &plan, &path), 0);
    let bytes = std::fs::read(&path).unwrap();
    let mut plain = Vec::new();
    open(
        bytes.as_slice(),
        &mut plain,
        &[7; 32],
        &Binding([3; 65]),
        Purpose::Archive,
        plan.length,
    )
    .unwrap();
    roster::parse_into(plain.as_slice(), &mut Sink::default(), "owner").unwrap();
    plain.fill(0);
    assert_eq!(c_seal(&mut c, &plan, &path), 4);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
}
#[test]
fn c_export_metadata_change_cancel_invalid_length_and_publish_denial_leave_no_destination() {
    let dir = Directory::new();
    let path = dir.0.join("dummy.cipher");
    let mut c = Bridge {
        source: Snapshot::new(),
        deny: false,
        malformed_length: false,
    };
    let plan = c_measure(&mut c);
    c.source.message.body = Some("public other".into());
    assert_eq!(c_seal(&mut c, &plan, &path), 2);
    assert!(!path.exists());
    c.source.message.body = Some("public dummy".into());
    c.deny = true;
    assert_eq!(c_seal(&mut c, &plan, &path), 3);
    assert!(!path.exists());
    c.malformed_length = true;
    assert_eq!(c_measure(&mut c).status, 2);
    c.malformed_length = false;
    c.source.cancel = Some(Arc::new(AtomicBool::new(true)));
    assert_eq!(c_measure(&mut c).status, 6);
    assert_eq!(c_seal(&mut c, &plan, &path), 6);
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 0);
}

#[test]
fn invalid_binding_rejects_before_producer_io_with_default_sigpipe() {
    if !sigpipe::child_case("invalid_binding_rejects_before_producer_io_with_default_sigpipe") {
        return;
    }
    let mut source = Snapshot::new();
    let cancel = AtomicBool::new(false);
    let measure = export::measure(&mut source, layout(), "owner", &cancel).unwrap();
    assert!(matches!(
        export::seal_snapshot(
            &mut source,
            Vec::new(),
            layout(),
            "owner",
            &measure,
            &[7; 32],
            &Binding([0; 65]),
            &cancel
        ),
        Err(Error::Input)
    ));
    assert_eq!(source.reads, 0);
}
