/*
 * chrono-protocol
 * history06_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/27.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use prost::Message;
#[path = "support/sigpipe.rs"]
mod sigpipe;
use chrono_protocol_codec::{
    history::{Delivery, HistoryMessage, Protection},
    history06::*,
};
use chrono_protocol_media::{
    archive::Presence,
    history06_archive::{self as archive, FileReference, HistorySink, Limits, StagingSink},
    history06_export::{self as export, Source},
    history_export::Layout,
    history_roster_archive::HistoryConversation,
    *,
};
use std::{
    io::{Cursor, Read},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
const OWNER: &str = "11111111111111111111111111111111";
const ARCHIVE: [u8; 16] = [9; 16];
const PNG: &[u8] = include_bytes!("fixtures/opaque-blue-one-pixel.png");
fn limits() -> Limits {
    Limits {
        original_bytes: 64 * 1024 * 1024,
        preview_bytes: 64 * 1024 * 1024,
    }
}
fn common() -> HistoryMessage {
    let mut v = HistoryMessage::default();
    v.version = 1;
    v.thread_id = "old:thread".into();
    v.message_id = "old:message".into();
    v.sender_state = 1;
    v.sender_user_id = Some(OWNER.into());
    v.body = Some("public dummy".into());
    v.protection = 3;
    v.delivery = 1;
    v.expected_attachment_count = Some(1);
    v
}
fn roster() -> HistoryConversation {
    HistoryConversation {
        version: 1,
        thread_id: "old:thread".into(),
        peer_user_id: Some("peer".into()),
        connection_id: None,
        display_name: "Public dummy".into(),
        avatar_asset_reference: None,
        relationship: 0,
        archived_status: 4,
        created_at_utc_micros: None,
    }
}
fn representation(role: LegacyRole, included: bool) -> LegacyRepresentation {
    if included {
        LegacyRepresentation {
            role: role as i32,
            included: Some(LegacyIncluded {
                local_reference: vec![role as u8; 16],
                measured_length: PNG.len() as u64,
                measured_sha256: ciphertext_digest(PNG).unwrap().to_vec(),
            }),
            missing: None,
        }
    } else {
        LegacyRepresentation {
            role: role as i32,
            included: None,
            missing: Some(LegacyMissing { reason: 1 }),
        }
    }
}
fn message(original: bool, preview: bool) -> History06Message {
    History06Message {
        schema_version: 6,
        common_history_v1: common().encode_to_vec(),
        archive_local_id: ARCHIVE.to_vec(),
        legacy_origin: 1,
        unresolved_attachment_count: 0,
        legacy_attachments: vec![LegacyAttachment {
            original_attachment_id: "旧添付-1".into(),
            file_name: "dummy.png".into(),
            mime_type: "image/png".into(),
            declared_length: Some(PNG.len() as u64),
            historical_sha256: Some(ciphertext_digest(PNG).unwrap().to_vec()),
            width: 1,
            height: 1,
            original: Some(representation(LegacyRole::Original, original)),
            preview: Some(representation(LegacyRole::Preview, preview)),
        }],
    }
}
fn reference(kind: u8) -> FileReference {
    FileReference {
        thread_id: "old:thread".into(),
        message_id: "old:message".into(),
        kind,
        reference: "旧添付-1".as_bytes().to_vec(),
    }
}
struct Snapshot {
    message: History06Message,
    bytes: Cursor<Vec<u8>>,
    reads: usize,
    extra: bool,
    cancel: Option<Arc<AtomicBool>>,
}
impl Snapshot {
    fn new(original: bool, preview: bool) -> Self {
        Self {
            message: message(original, preview),
            bytes: Cursor::new(PNG.to_vec()),
            reads: 0,
            extra: false,
            cancel: None,
        }
    }
}
impl Source for Snapshot {
    fn conversation(&mut self, _: u32) -> Result<HistoryConversation> {
        Ok(roster())
    }
    fn message(&mut self, _: u32) -> Result<History06Message> {
        Ok(self.message.clone())
    }
    fn file(&mut self, index: u32) -> Result<(FileReference, Presence)> {
        self.bytes = Cursor::new(PNG.to_vec());
        if self.extra {
            self.bytes.get_mut().push(1);
        }
        let value = self.message.legacy_attachments[0].clone();
        let present = if index == 0 {
            value.original.as_ref().unwrap()
        } else {
            value.preview.as_ref().unwrap()
        };
        Ok((
            reference(if index == 0 { 4 } else { 5 }),
            if present.included.is_some() {
                Presence::Included
            } else {
                Presence::NotDownloaded
            },
        ))
    }
    fn read_file(&mut self, _: u32, out: &mut [u8]) -> std::io::Result<usize> {
        assert!(out.len() <= 8192);
        self.reads += 1;
        if let Some(flag) = &self.cancel {
            flag.store(true, Ordering::Release);
        }
        self.bytes.read(out)
    }
}
fn layout() -> Layout {
    Layout {
        conversations: 1,
        messages: 1,
        files: 2,
    }
}
fn binding() -> Binding {
    let mut value = Binding([3; 65]);
    value.0[1..17].fill(0x11);
    value
}
fn sealed(source: &mut Snapshot) -> (Vec<u8>, u64) {
    let flag = AtomicBool::new(false);
    let plan = export::measure(source, layout(), ARCHIVE, limits(), OWNER, &flag).unwrap();
    assert_eq!(source.reads, 0);
    let cipher = export::seal_snapshot(
        source,
        Vec::new(),
        layout(),
        ARCHIVE,
        limits(),
        OWNER,
        &plan,
        &[7; 32],
        &binding(),
        &flag,
    )
    .unwrap();
    (cipher, plan.plaintext_length)
}
#[derive(Default)]
struct Sink {
    events: Vec<u8>,
    messages: Vec<History06Message>,
    files: Vec<Vec<u8>>,
    active: bool,
    current: Option<usize>,
    fail_chunk: bool,
    cancel: Option<Arc<AtomicBool>>,
    expected_length: Option<u64>,
}
impl HistorySink for Sink {
    fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
        self.events.push(7);
        Ok(())
    }
    fn message(&mut self, v: &History06Message) -> Result<()> {
        self.events.push(1);
        self.messages.push(v.clone());
        if let Some(flag) = &self.cancel {
            flag.store(true, Ordering::Release);
        }
        Ok(())
    }
    fn file_begin(&mut self, v: &FileReference, presence: Presence, length: u64) -> Result<()> {
        assert!(matches!(v.kind, 4 | 5));
        self.events.push(2);
        if presence == Presence::Included {
            assert_eq!(length, self.expected_length.unwrap_or(PNG.len() as u64));
            self.current = Some(self.files.len());
            self.files.push(Vec::new());
        } else {
            assert_eq!(length, 0);
            self.current = None;
        }
        Ok(())
    }
    fn file_chunk(&mut self, bytes: &[u8]) -> Result<()> {
        assert!(bytes.len() <= 8192);
        if self.fail_chunk {
            return Err(Error::Io);
        }
        self.files[self.current.unwrap()].extend_from_slice(bytes);
        self.events.push(3);
        Ok(())
    }
    fn file_end(&mut self) -> Result<()> {
        self.current = None;
        self.events.push(4);
        Ok(())
    }
}
impl StagingSink for Sink {
    fn begin(&mut self) -> Result<()> {
        self.events.push(0);
        Ok(())
    }
    fn commit(&mut self, _: &archive::Counts) -> Result<()> {
        self.events.push(5);
        self.active = true;
        Ok(())
    }
    fn abort(&mut self) {
        self.events.push(6);
        self.active = false;
        self.files.clear();
    }
}
fn restore(
    cipher: &[u8],
    total: u64,
    sink: &mut Sink,
    flag: &AtomicBool,
) -> Result<archive::Counts> {
    archive::restore_stream(
        cipher,
        sink,
        &[7; 32],
        &binding(),
        total,
        &ciphertext_digest(cipher)?,
        flag,
        OWNER,
        limits(),
    )
}
#[test]
fn mixed_original_preview_presence_roundtrips_and_missing_never_reads() {
    for (original, preview) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut source = Snapshot::new(original, preview);
        let (cipher, total) = sealed(&mut source);
        assert_eq!(source.reads, 2 * (original as usize + preview as usize));
        let mut sink = Sink::default();
        let counts = restore(&cipher, total, &mut sink, &AtomicBool::new(false)).unwrap();
        assert!(sink.active);
        assert_eq!(sink.events.last(), Some(&5));
        assert_eq!(counts.included, original as u32 + preview as u32);
        assert_eq!(counts.missing, 2 - counts.included);
        assert!(sink.files.iter().all(|v| v == PNG));
        assert_eq!(sink.messages[0].legacy_origin, 1);
    }
}
#[test]
fn authenticated_outer_tamper_partial_digest_and_staging_failure_never_activate() {
    if !sigpipe::child_case(
        "authenticated_outer_tamper_partial_digest_and_staging_failure_never_activate",
    ) {
        return;
    }
    let (cipher, total) = sealed(&mut Snapshot::new(true, true));
    for kind in 0..5 {
        let mut bytes = cipher.clone();
        let mut digest = ciphertext_digest(bytes.as_slice()).unwrap();
        if kind == 0 {
            *bytes.last_mut().unwrap() ^= 1;
            digest = ciphertext_digest(bytes.as_slice()).unwrap();
        }
        if kind == 1 {
            bytes.truncate(bytes.len() - 1);
            digest = ciphertext_digest(bytes.as_slice()).unwrap();
        }
        if kind == 2 {
            digest[0] ^= 1;
        }
        if kind == 3 {
            bytes.push(0);
            digest = ciphertext_digest(bytes.as_slice()).unwrap();
        }
        let mut sink = Sink {
            fail_chunk: kind == 4,
            ..Default::default()
        };
        assert!(archive::restore_stream(
            bytes.as_slice(),
            &mut sink,
            &[7; 32],
            &binding(),
            total,
            &digest,
            &AtomicBool::new(false),
            OWNER,
            limits()
        )
        .is_err());
        assert!(!sink.active);
        assert!(!sink.events.contains(&5));
        assert_eq!(sink.events.last(), Some(&6));
        assert!(sink.files.is_empty());
    }
}
#[test]
fn cancellation_before_and_during_staging_and_export_do_not_commit() {
    if !sigpipe::child_case("cancellation_before_and_during_staging_and_export_do_not_commit") {
        return;
    }
    let (cipher, total) = sealed(&mut Snapshot::new(true, true));
    for before in [false, true] {
        let flag = Arc::new(AtomicBool::new(before));
        let mut sink = Sink {
            cancel: Some(flag.clone()),
            ..Default::default()
        };
        assert!(restore(&cipher, total, &mut sink, &flag).is_err());
        assert!(!sink.active);
        assert_eq!(sink.events.last(), Some(&6));
    }
    let flag = Arc::new(AtomicBool::new(false));
    let mut source = Snapshot::new(true, true);
    let plan = export::measure(&mut source, layout(), ARCHIVE, limits(), OWNER, &flag).unwrap();
    source.cancel = Some(flag.clone());
    assert!(export::seal_snapshot(
        &mut source,
        Vec::new(),
        layout(),
        ARCHIVE,
        limits(),
        OWNER,
        &plan,
        &[7; 32],
        &binding(),
        &flag
    )
    .is_err());
}
#[test]
fn mutation_wrong_role_binding_digest_extra_bytes_and_archive_id_reject() {
    for kind in 0..5 {
        let mut source = Snapshot::new(true, true);
        let flag = AtomicBool::new(false);
        let plan = export::measure(&mut source, layout(), ARCHIVE, limits(), OWNER, &flag).unwrap();
        match kind {
            0 => {
                source.message.legacy_attachments[0]
                    .original
                    .as_mut()
                    .unwrap()
                    .included
                    .as_mut()
                    .unwrap()
                    .measured_sha256[0] ^= 1
            }
            1 => {
                source.message.legacy_attachments[0]
                    .original
                    .as_mut()
                    .unwrap()
                    .role = 5
            }
            2 => source.extra = true,
            3 => source.message.archive_local_id = vec![8; 16],
            _ => {
                source.message.common_history_v1 = {
                    let mut c = common();
                    c.body = Some("changed public dummy".into());
                    c.encode_to_vec()
                }
            }
        }
        assert!(export::seal_snapshot(
            &mut source,
            Vec::new(),
            layout(),
            ARCHIVE,
            limits(),
            OWNER,
            &plan,
            &[7; 32],
            &binding(),
            &flag
        )
        .is_err());
    }
}
#[test]
fn pending_owner_delivery_and_rebackup_contents_stay_archive_only() {
    for delivery in [Delivery::DraftPending, Delivery::DraftFailed] {
        let mut source = Snapshot::new(false, true);
        let mut common = common();
        common.protection = Protection::ClientE2ee as i32;
        common.delivery = delivery as i32;
        source.message.common_history_v1 = common.encode_to_vec();
        source.message.legacy_origin = 2;
        let (cipher, total) = sealed(&mut source);
        let mut sink = Sink::default();
        restore(&cipher, total, &mut sink, &AtomicBool::new(false)).unwrap();
        let restored = sink.messages.pop().unwrap();
        let common = restored
            .validate_for_owner(OWNER, limits().protocol().unwrap())
            .unwrap();
        assert_eq!(common.delivery, delivery as i32);
        assert!(restored
            .validate_for_owner("other", limits().protocol().unwrap())
            .is_err());
        let mut rebackup = Snapshot::new(false, true);
        rebackup.message = restored;
        let (cipher, total) = sealed(&mut rebackup);
        let mut again = Sink::default();
        restore(&cipher, total, &mut again, &AtomicBool::new(false)).unwrap();
        assert_eq!(again.files[0], PNG);
        assert_eq!(again.messages[0].legacy_origin, 2);
    }
}

#[repr(C)]
struct Buffer {
    ptr: *mut u8,
    len: usize,
    status: i32,
}
#[repr(C)]
struct Plan {
    plaintext_length: u64,
    metadata_digest: [u8; 32],
    status: i32,
}
use std::{
    ffi::c_void,
    fs,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::PathBuf,
    sync::atomic::AtomicUsize,
};
type Metadata = extern "C" fn(u8, u32, *mut u8, usize, *mut usize, *mut c_void) -> i32;
type FileRead = extern "C" fn(u32, *mut u8, usize, *mut usize, *mut c_void) -> i32;
type Cancel = extern "C" fn(*mut c_void) -> u8;
type Permit = extern "C" fn(*mut c_void) -> i32;
type Event = extern "C" fn(u8, *const u8, usize, *mut c_void) -> i32;
unsafe extern "C" {
    fn st_e2ee_history06_transcode(
        mode: u8,
        limits: Limits,
        input: *const u8,
        len: usize,
    ) -> Buffer;
    fn st_e2ee_history_free(value: Buffer);
    fn st_e2ee_history06_measure(
        layout: Layout,
        archive: *const u8,
        limits: Limits,
        owner: *const u8,
        owner_len: usize,
        metadata: Option<Metadata>,
        read: Option<FileRead>,
        cancel: Option<Cancel>,
        context: *mut c_void,
    ) -> Plan;
    fn st_e2ee_history06_seal(
        layout: Layout,
        archive: *const u8,
        limits: Limits,
        owner: *const u8,
        owner_len: usize,
        plan: *const Plan,
        key: *const u8,
        binding: *const u8,
        output: *const u8,
        output_len: usize,
        metadata: Option<Metadata>,
        read: Option<FileRead>,
        cancel: Option<Cancel>,
        permit: Option<Permit>,
        context: *mut c_void,
        digest: *mut u8,
    ) -> i32;
    fn st_e2ee_history06_restore_staged(
        limits: Limits,
        key: *const u8,
        binding: *const u8,
        input: *const u8,
        input_len: usize,
        total: u64,
        digest: *const u8,
        owner: *const u8,
        owner_len: usize,
        event: Option<Event>,
        cancel: Option<Cancel>,
        context: *mut c_void,
    ) -> i32;
    fn st_e2ee_history06_verify_prepared(
        limits: Limits,
        key: *const u8,
        binding: *const u8,
        input: *const u8,
        input_len: usize,
        total: u64,
        digest: *const u8,
        owner: *const u8,
        owner_len: usize,
        cancel: Option<Cancel>,
        context: *mut c_void,
    ) -> i32;
}
fn transcode(mode: u8, input: &[u8]) -> std::result::Result<Vec<u8>, i32> {
    let value = unsafe { st_e2ee_history06_transcode(mode, limits(), input.as_ptr(), input.len()) };
    if value.status != 0 {
        return Err(value.status);
    }
    let bytes = unsafe { std::slice::from_raw_parts(value.ptr, value.len) }.to_vec();
    unsafe { st_e2ee_history_free(value) };
    Ok(bytes)
}
struct Context {
    source: Snapshot,
    events: Vec<u8>,
    cancel: bool,
    permit: bool,
}
extern "C" fn metadata(
    kind: u8,
    index: u32,
    output: *mut u8,
    cap: usize,
    len: *mut usize,
    context: *mut c_void,
) -> i32 {
    let context = unsafe { &mut *context.cast::<Context>() };
    let bytes = match kind {
        0 => roster().encode_to_vec(),
        1 => context.source.message.encode_to_vec(),
        2 => {
            let Ok((r, p)) = context.source.file(index) else {
                return 3;
            };
            serde_json::to_vec(&serde_json::json!({"thread_id":r.thread_id,"message_id":r.message_id,"kind":r.kind,"reference":r.reference,"presence":p as u8})).unwrap()
        }
        _ => return 3,
    };
    if bytes.len() > cap {
        return 3;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, bytes.len());
        *len = bytes.len();
    }
    0
}
extern "C" fn file_read(
    index: u32,
    output: *mut u8,
    cap: usize,
    len: *mut usize,
    context: *mut c_void,
) -> i32 {
    let context = unsafe { &mut *context.cast::<Context>() };
    let out = unsafe { std::slice::from_raw_parts_mut(output, cap) };
    match context.source.read_file(index, out) {
        Ok(n) => {
            unsafe {
                *len = n;
            }
            0
        }
        Err(_) => 3,
    }
}
extern "C" fn cancelled(context: *mut c_void) -> u8 {
    u8::from(unsafe { &*context.cast::<Context>() }.cancel)
}
extern "C" fn permit(context: *mut c_void) -> i32 {
    if unsafe { &*context.cast::<Context>() }.permit {
        0
    } else {
        6
    }
}
extern "C" fn event(kind: u8, _: *const u8, _: usize, context: *mut c_void) -> i32 {
    unsafe { &mut *context.cast::<Context>() }.events.push(kind);
    0
}
static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "safetap-history06-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn actual_c_abi_measure_seal_restore_and_prepared_header_verification() {
    let temp = Temp::new();
    let path = temp.0.join("private.cipher");
    let path_bytes = path.as_os_str().as_bytes();
    let mut context = Context {
        source: Snapshot::new(false, true),
        events: Vec::new(),
        cancel: false,
        permit: true,
    };
    let ptr = (&mut context as *mut Context).cast();
    let plan = unsafe {
        st_e2ee_history06_measure(
            layout(),
            ARCHIVE.as_ptr(),
            limits(),
            OWNER.as_ptr(),
            OWNER.len(),
            Some(metadata),
            Some(file_read),
            Some(cancelled),
            ptr,
        )
    };
    assert_eq!(plan.status, 0);
    assert_eq!(context.source.reads, 0);
    let mut digest = [0; 32];
    let key = [7; 32];
    let binding = binding();
    let run = |digest: &mut [u8; 32]| unsafe {
        st_e2ee_history06_seal(
            layout(),
            ARCHIVE.as_ptr(),
            limits(),
            OWNER.as_ptr(),
            OWNER.len(),
            &plan,
            key.as_ptr(),
            binding.0.as_ptr(),
            path_bytes.as_ptr(),
            path_bytes.len(),
            Some(metadata),
            Some(file_read),
            Some(cancelled),
            Some(permit),
            ptr,
            digest.as_mut_ptr(),
        )
    };
    assert_eq!(run(&mut digest), 0);
    let accepted_digest = digest;
    assert_eq!(run(&mut digest), 4);
    assert_eq!(
        unsafe {
            st_e2ee_history06_restore_staged(
                limits(),
                key.as_ptr(),
                binding.0.as_ptr(),
                path_bytes.as_ptr(),
                path_bytes.len(),
                plan.plaintext_length,
                accepted_digest.as_ptr(),
                OWNER.as_ptr(),
                OWNER.len(),
                Some(event),
                Some(cancelled),
                ptr,
            )
        },
        0
    );
    assert_eq!(context.events.last(), Some(&5));
    let cipher = fs::read(&path).unwrap();
    let prepared = temp.0.join("prepared.safetapbackup");
    let prepared_bytes = prepared.as_os_str().as_bytes();
    let mut wrapper = b"STBKUP01".to_vec();
    wrapper.extend_from_slice(&[1, 6, binding.0[0], 0]);
    wrapper.extend_from_slice(&binding.0);
    wrapper.extend_from_slice(&plan.plaintext_length.to_be_bytes());
    wrapper.extend_from_slice(&(cipher.len() as u64).to_be_bytes());
    wrapper.extend_from_slice(&accepted_digest);
    wrapper.extend_from_slice(&cipher);
    fs::write(&prepared, &wrapper).unwrap();
    let verify = || unsafe {
        st_e2ee_history06_verify_prepared(
            limits(),
            key.as_ptr(),
            binding.0.as_ptr(),
            prepared_bytes.as_ptr(),
            prepared_bytes.len(),
            plan.plaintext_length,
            accepted_digest.as_ptr(),
            OWNER.as_ptr(),
            OWNER.len(),
            Some(cancelled),
            ptr,
        )
    };
    assert_eq!(verify(), 0);
    wrapper[9] = 5;
    fs::write(&prepared, &wrapper).unwrap();
    assert_eq!(verify(), 2);
    wrapper[9] = 6;
    *wrapper.last_mut().unwrap() ^= 1;
    fs::write(&prepared, &wrapper).unwrap();
    assert_ne!(verify(), 0);
    context.cancel = true;
    assert_eq!(verify(), 6);
}
#[test]
fn bounded_c_json_transcode_roundtrip_rejects_duplicate_unknown_and_overlarge_arrays() {
    let value = message(false, true);
    let bytes = value.encode_to_vec();
    let json = transcode(0, &bytes).unwrap();
    assert_eq!(transcode(1, &json).unwrap(), bytes);
    let mut parsed: serde_json::Value = serde_json::from_slice(&json).unwrap();
    parsed["unexpected"] = serde_json::json!(1);
    assert!(transcode(1, &serde_json::to_vec(&parsed).unwrap()).is_err());
    let mut parsed: serde_json::Value = serde_json::from_slice(&json).unwrap();
    let original = parsed["legacy_attachments"][0].clone();
    parsed["legacy_attachments"] = serde_json::json!([
        original.clone(),
        original.clone(),
        original.clone(),
        original.clone(),
        original.clone(),
        original.clone(),
        original
    ]);
    assert!(transcode(1, &serde_json::to_vec(&parsed).unwrap()).is_err());
    let mut parsed: serde_json::Value = serde_json::from_slice(&json).unwrap();
    parsed["common_history_v1"] = serde_json::json!(vec![0u8; 32769]);
    assert!(transcode(1, &serde_json::to_vec(&parsed).unwrap()).is_err());
    let mut duplicate = json;
    duplicate.pop();
    duplicate.extend_from_slice(b",\"schema_version\":6}");
    assert!(transcode(1, &duplicate).is_err());
}
#[test]
fn fixed_old_empty_05_raw_vector_is_unchanged_and_formats_reject_each_other() {
    struct Old;
    impl history_archive::HistorySink for Old {}
    impl history_roster_archive::HistorySink for Old {}
    let old = b"STHIST05\0\0\0\0\0\0\0\0\0\0\0\0";
    history_roster_archive::parse_into(old.as_slice(), &mut Old, OWNER).unwrap();
    assert!(archive::parse_into(old.as_slice(), &mut Sink::default(), OWNER, limits()).is_err());
    let current = archive::Builder::new(
        Vec::new(),
        Layout {
            conversations: 0,
            messages: 0,
            files: 0,
        },
        ARCHIVE,
        limits(),
    )
    .unwrap()
    .finish()
    .unwrap();
    assert!(history_roster_archive::parse_into(current.as_slice(), &mut Old, OWNER).is_err());
    archive::parse_into(current.as_slice(), &mut Sink::default(), OWNER, limits()).unwrap();
}
#[test]
fn global_reference_tokens_and_count_limits_and_presence_lies_reject() {
    let mut measurement = archive::Measurement::new(
        Layout {
            conversations: 1,
            messages: 2,
            files: 4,
        },
        ARCHIVE,
        limits(),
    )
    .unwrap();
    measurement.conversation(&roster()).unwrap();
    measurement.message(&message(true, true)).unwrap();
    let mut other = message(true, true);
    let mut common = common();
    common.message_id = "other:message".into();
    other.common_history_v1 = common.encode_to_vec();
    assert!(measurement.message(&other).is_err());
    let mut builder = archive::Builder::new(Vec::new(), layout(), ARCHIVE, limits()).unwrap();
    builder.conversation(&roster()).unwrap();
    builder.message(&message(false, true)).unwrap();
    let mut plaintext = PNG;
    assert!(builder
        .file(&reference(4), Presence::Included, &mut plaintext)
        .is_err());
    assert!(builder.finish().is_err());
    assert!(archive::Measurement::new(
        Layout {
            conversations: 10001,
            messages: 0,
            files: 0
        },
        ARCHIVE,
        limits()
    )
    .is_err());
    assert!(archive::Measurement::new(
        Layout {
            conversations: 0,
            messages: 100001,
            files: 0
        },
        ARCHIVE,
        limits()
    )
    .is_err());
    assert!(archive::Measurement::new(
        Layout {
            conversations: 0,
            messages: 0,
            files: 20001
        },
        ARCHIVE,
        limits()
    )
    .is_err());
}
#[test]
fn valid_outer_auth_cannot_hide_wrong_local_binding_or_file_digest() {
    let (cipher, total) = sealed(&mut Snapshot::new(true, true));
    let mut plain = Vec::new();
    open(
        cipher.as_slice(),
        &mut plain,
        &[7; 32],
        &binding(),
        Purpose::Archive,
        total,
    )
    .unwrap();
    for wrong_binding in [true, false] {
        let mut bad = plain.clone();
        if wrong_binding {
            let needle = b"SafeTap/archive-local-legacy-file/v1\0";
            let index = bad.windows(needle.len()).position(|v| v == needle).unwrap();
            bad[index] ^= 1;
        } else {
            *bad.last_mut().unwrap() ^= 1;
        }
        let mut outer = Vec::new();
        seal(
            bad.as_slice(),
            &mut outer,
            &[7; 32],
            &binding(),
            Purpose::Archive,
            total,
        )
        .unwrap();
        let mut sink = Sink::default();
        assert!(restore(&outer, total, &mut sink, &AtomicBool::new(false)).is_err());
        assert!(!sink.active);
        assert!(!sink.events.contains(&5));
    }
}

#[test]
fn legacy_mls_cipher_and_existing_private_draft_share_one06_plan_without_changing05_bytes() {
    use chrono_protocol_codec::{history::DraftAttachment, AttachmentManifest};
    let mut media_binding = Binding([0; 65]);
    media_binding.0[0] = 3;
    media_binding.0[1..17].fill(2);
    media_binding.0[17..33].fill(3);
    media_binding.0[33..49].fill(4);
    media_binding.0[49..].fill(5);
    let mut media_cipher = Vec::new();
    seal(
        PNG,
        &mut media_cipher,
        &[7; 32],
        &media_binding,
        Purpose::Media,
        PNG.len() as u64,
    )
    .unwrap();
    let mut mls = common();
    mls.message_id = "mls:message".into();
    mls.protection = 1;
    mls.e2ee_logical_id = Some(vec![4; 16]);
    mls.media_binding_context = Some(media_binding.0[..49].to_vec());
    mls.attachments = vec![AttachmentManifest {
        blob_id: vec![6; 16],
        representation_id: vec![5; 16],
        content_key: vec![7; 32],
        cipher_sha256: ciphertext_digest(media_cipher.as_slice()).unwrap().to_vec(),
        plaintext_length: PNG.len() as u64,
        file_name: "dummy.png".into(),
        mime_type: "image/png".into(),
        width: 1,
        height: 1,
        duration_ms: 0,
        format_version: 1,
        thumbnail: None,
    }];
    let mut draft = common();
    draft.message_id = "draft:message".into();
    draft.protection = 1;
    draft.delivery = 2;
    draft.draft_attachments = vec![DraftAttachment {
        local_attachment_id: "draft-1".into(),
        file_name: "dummy.png".into(),
        mime_type: "image/png".into(),
        plaintext_length: PNG.len() as u64,
        width: 1,
        height: 1,
    }];
    let wrap = |base: &HistoryMessage| History06Message {
        schema_version: 6,
        common_history_v1: base.encode_to_vec(),
        archive_local_id: ARCHIVE.to_vec(),
        legacy_attachments: Vec::new(),
        legacy_origin: 0,
        unresolved_attachment_count: 0,
    };
    let layout = Layout {
        conversations: 1,
        messages: 3,
        files: 4,
    };
    let mut builder = archive::Builder::new(Vec::new(), layout, ARCHIVE, limits()).unwrap();
    builder.conversation(&roster()).unwrap();
    builder.message(&message(false, true)).unwrap();
    builder.message(&wrap(&mls)).unwrap();
    builder.message(&wrap(&draft)).unwrap();
    builder
        .file(
            &reference(4),
            Presence::NotDownloaded,
            &mut std::io::empty(),
        )
        .unwrap();
    builder
        .file(&reference(5), Presence::Included, &mut Cursor::new(PNG))
        .unwrap();
    let mls_ref = FileReference {
        thread_id: mls.thread_id.clone(),
        message_id: mls.message_id.clone(),
        kind: 1,
        reference: vec![5; 16],
    };
    builder
        .file(&mls_ref, Presence::Included, &mut media_cipher.as_slice())
        .unwrap();
    let draft_ref = FileReference {
        thread_id: draft.thread_id.clone(),
        message_id: draft.message_id.clone(),
        kind: 3,
        reference: b"draft-1".to_vec(),
    };
    builder
        .file(&draft_ref, Presence::Included, &mut Cursor::new(PNG))
        .unwrap();
    let plain = builder.finish().unwrap();
    #[derive(Default)]
    struct Mixed {
        files: Vec<Vec<u8>>,
        messages: usize,
    }
    impl HistorySink for Mixed {
        fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
            Ok(())
        }
        fn message(&mut self, _: &History06Message) -> Result<()> {
            self.messages += 1;
            Ok(())
        }
        fn file_begin(&mut self, _: &FileReference, _: Presence, _: u64) -> Result<()> {
            self.files.push(Vec::new());
            Ok(())
        }
        fn file_chunk(&mut self, bytes: &[u8]) -> Result<()> {
            self.files.last_mut().unwrap().extend_from_slice(bytes);
            Ok(())
        }
        fn file_end(&mut self) -> Result<()> {
            Ok(())
        }
    }
    let mut sink = Mixed::default();
    let counts = archive::parse_into(plain.as_slice(), &mut sink, OWNER, limits()).unwrap();
    assert_eq!(counts.files, 4);
    assert_eq!(sink.messages, 3);
    assert!(sink.files[0].is_empty());
    assert_eq!(sink.files[1], PNG);
    assert_eq!(sink.files[2], media_cipher);
    assert_eq!(sink.files[3], PNG);
}
#[test]
fn every_partial06_plain_stream_and_cancelled_or_denied_c_export_fail_closed() {
    let (cipher, total) = sealed(&mut Snapshot::new(true, true));
    let mut plain = Vec::new();
    open(
        cipher.as_slice(),
        &mut plain,
        &[7; 32],
        &binding(),
        Purpose::Archive,
        total,
    )
    .unwrap();
    for end in 0..plain.len() {
        assert!(archive::parse_into(&plain[..end], &mut Sink::default(), OWNER, limits()).is_err());
    }
    let mut extra = plain;
    extra.push(0);
    assert!(archive::parse_into(extra.as_slice(), &mut Sink::default(), OWNER, limits()).is_err());
    let temp = Temp::new();
    let path = temp.0.join("denied.cipher");
    let path = path.as_os_str().as_bytes();
    let mut context = Context {
        source: Snapshot::new(false, true),
        events: Vec::new(),
        cancel: false,
        permit: false,
    };
    let ptr = (&mut context as *mut Context).cast();
    let plan = unsafe {
        st_e2ee_history06_measure(
            layout(),
            ARCHIVE.as_ptr(),
            limits(),
            OWNER.as_ptr(),
            OWNER.len(),
            Some(metadata),
            Some(file_read),
            Some(cancelled),
            ptr,
        )
    };
    assert_eq!(plan.status, 0);
    let mut digest = [0; 32];
    assert_eq!(
        unsafe {
            st_e2ee_history06_seal(
                layout(),
                ARCHIVE.as_ptr(),
                limits(),
                OWNER.as_ptr(),
                OWNER.len(),
                &plan,
                [7; 32].as_ptr(),
                binding().0.as_ptr(),
                path.as_ptr(),
                path.len(),
                Some(metadata),
                Some(file_read),
                Some(cancelled),
                Some(permit),
                ptr,
                digest.as_mut_ptr(),
            )
        },
        6
    );
    assert!(fs::read_dir(&temp.0).unwrap().next().is_none());
    context.cancel = true;
    let plan = unsafe {
        st_e2ee_history06_measure(
            layout(),
            ARCHIVE.as_ptr(),
            limits(),
            OWNER.as_ptr(),
            OWNER.len(),
            Some(metadata),
            Some(file_read),
            Some(cancelled),
            ptr,
        )
    };
    assert_eq!(plan.status, 6);
}

#[test]
fn invalid06_binding_rejects_before_source_reads_with_default_sigpipe() {
    if !sigpipe::child_case("invalid06_binding_rejects_before_source_reads_with_default_sigpipe") {
        return;
    }
    let mut source = Snapshot::new(true, true);
    let flag = AtomicBool::new(false);
    let plan = export::measure(&mut source, layout(), ARCHIVE, limits(), OWNER, &flag).unwrap();
    assert!(matches!(
        export::seal_snapshot(
            &mut source,
            Vec::new(),
            layout(),
            ARCHIVE,
            limits(),
            OWNER,
            &plan,
            &[7; 32],
            &Binding([0; 65]),
            &flag
        ),
        Err(Error::Input)
    ));
    assert_eq!(source.reads, 0);
}

#[test]
fn input_eio_during06_attachment_stays_io_and_aborts() {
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
    let bytes = vec![0x44; 2 * 1_048_576];
    let digest = ciphertext_digest(bytes.as_slice()).unwrap();
    let mut message = message(true, false);
    let attachment = &mut message.legacy_attachments[0];
    attachment.declared_length = Some(bytes.len() as u64);
    attachment.historical_sha256 = Some(digest.to_vec());
    let included = attachment
        .original
        .as_mut()
        .unwrap()
        .included
        .as_mut()
        .unwrap();
    included.measured_length = bytes.len() as u64;
    included.measured_sha256 = digest.to_vec();
    let mut builder = archive::Builder::new(Vec::new(), layout(), ARCHIVE, limits()).unwrap();
    builder.conversation(&roster()).unwrap();
    builder.message(&message).unwrap();
    builder
        .file(&reference(4), Presence::Included, &mut bytes.as_slice())
        .unwrap();
    builder
        .file(&reference(5), Presence::NotDownloaded, &mut &[][..])
        .unwrap();
    let plain = builder.finish().unwrap();
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &[7; 32],
        &binding(),
        Purpose::Archive,
        plain.len() as u64,
    )
    .unwrap();
    let digest = ciphertext_digest(cipher.as_slice()).unwrap();
    let mut source = FailingInput {
        bytes: &cipher,
        remaining: 44 + 21 + 1_048_576,
        failed: false,
    };
    let mut sink = Sink {
        expected_length: Some(bytes.len() as u64),
        ..Sink::default()
    };
    let result = archive::restore_stream(
        &mut source,
        &mut sink,
        &[7; 32],
        &binding(),
        plain.len() as u64,
        &digest,
        &AtomicBool::new(false),
        OWNER,
        limits(),
    );
    assert!(source.failed, "must reach the injected input EIO");
    assert!(
        sink.events.contains(&3),
        "must fail inside the included attachment"
    );
    assert!(!sink.events.contains(&5));
    assert_eq!(sink.events.last(), Some(&6));
    assert!(!sink.active);
    assert!(sink.files.is_empty());
    assert_eq!(result, Err(Error::Io));
}
