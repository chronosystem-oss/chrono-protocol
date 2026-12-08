/*
 * chrono-protocol
 * ffi_history06.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/27.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Caller-worker pull callbacks, borrowed buffers, app-private ciphertext only.
use crate::{
    archive::Presence,
    history06_archive::{FileReference, HistorySink, Limits, StagingSink},
    history06_export::{self as export, Source},
    history_export::Layout,
    history_roster_archive::HistoryConversation,
    Binding, Error, Result, SensitiveBuffer,
};
use prost::Message;
use chrono_protocol_codec::history06::{History06Message, MAX_HISTORY06_RECORD};
use serde::Deserialize;
use std::{
    ffi::c_void,
    os::unix::ffi::OsStrExt,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
type Metadata = extern "C" fn(u8, u32, *mut u8, usize, *mut usize, *mut c_void) -> i32;
type FileRead = extern "C" fn(u32, *mut u8, usize, *mut usize, *mut c_void) -> i32;
type Cancel = extern "C" fn(*mut c_void) -> u8;
type Permit = extern "C" fn(*mut c_void) -> i32;
fn callback_result(code: i32, flag: &AtomicBool) -> Result<()> {
    match code {
        0 => Ok(()),
        6 => {
            flag.store(true, Ordering::Release);
            Err(Error::Cancelled)
        }
        _ => Err(Error::Io),
    }
}
#[repr(C)]
pub struct ExportPlan {
    pub plaintext_length: u64,
    pub metadata_digest: [u8; 32],
    pub status: i32,
}
fn status(error: Error) -> i32 {
    match error {
        Error::Input => 1,
        Error::Rejected => 2,
        Error::DestinationExists => 4,
        Error::Provider => 5,
        Error::Cancelled => 6,
        _ => 3,
    }
}
struct BorrowedSource<'a> {
    metadata: Metadata,
    read: FileRead,
    cancel: Cancel,
    context: *mut c_void,
    flag: &'a AtomicBool,
    limits: Limits,
}
impl BorrowedSource<'_> {
    fn check(&self) -> Result<()> {
        if (self.cancel)(self.context) != 0 {
            self.flag.store(true, Ordering::Release);
            return Err(Error::Cancelled);
        }
        Ok(())
    }
    fn result(&self, code: i32) -> Result<()> {
        callback_result(code, self.flag)
    }
    fn metadata(&mut self, kind: u8, index: u32, maximum: usize) -> Result<SensitiveBuffer> {
        self.check()?;
        let mut bytes = SensitiveBuffer(vec![0; maximum]);
        let mut written = 0;
        self.result((self.metadata)(
            kind,
            index,
            bytes.0.as_mut_ptr(),
            maximum,
            &mut written,
            self.context,
        ))?;
        if written == 0 || written > maximum {
            return Err(Error::Rejected);
        }
        bytes.0.truncate(written);
        Ok(bytes)
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileMetadata {
    thread_id: String,
    message_id: String,
    kind: u8,
    reference: Vec<u8>,
    presence: u8,
}
impl Source for BorrowedSource<'_> {
    fn conversation(&mut self, index: u32) -> Result<HistoryConversation> {
        HistoryConversation::decode_canonical(&self.metadata(0, index, 4096)?.0)
            .map_err(|_| Error::Rejected)
    }
    fn message(&mut self, index: u32) -> Result<History06Message> {
        History06Message::decode_canonical(
            &self.metadata(1, index, MAX_HISTORY06_RECORD)?.0,
            self.limits.protocol()?,
        )
        .map_err(|_| Error::Rejected)
    }
    fn file(&mut self, index: u32) -> Result<(FileReference, Presence)> {
        let value: FileMetadata = serde_json::from_slice(&self.metadata(2, index, 4096)?.0)
            .map_err(|_| Error::Rejected)?;
        if value.thread_id.is_empty()
            || value.thread_id.len() > 128
            || value.message_id.is_empty()
            || value.message_id.len() > 128
            || value.reference.is_empty()
            || value.reference.len() > 128
        {
            return Err(Error::Rejected);
        }
        let kind = value.kind;
        if !(1..=5).contains(&kind) {
            return Err(Error::Rejected);
        }
        let presence = match value.presence {
            0 => Presence::Included,
            1 => Presence::NotDownloaded,
            2 => Presence::Expired,
            3 => Presence::Quota,
            _ => return Err(Error::Rejected),
        };
        Ok((
            FileReference {
                thread_id: value.thread_id,
                message_id: value.message_id,
                kind,
                reference: value.reference,
            },
            presence,
        ))
    }
    fn read_file(&mut self, index: u32, bytes: &mut [u8]) -> std::io::Result<usize> {
        self.check()
            .map_err(|_| std::io::Error::other("cancelled"))?;
        let mut written = 0;
        self.result((self.read)(
            index,
            bytes.as_mut_ptr(),
            bytes.len(),
            &mut written,
            self.context,
        ))
        .map_err(|_| std::io::Error::other("source rejected"))?;
        if written > bytes.len() {
            return Err(std::io::Error::other("invalid source length"));
        }
        Ok(written)
    }
}
/// # Safety
/// Owner range and callbacks/context live synchronously until return. Metadata
/// callbacks write at most cap bytes and set out_len. kind0/1 are canonical
/// roster/message PB,kind2 is strict private file descriptor JSON. No throw,
/// reentry, logging or live-DB rereads. Included immutable file leases span both
/// measure and seal calls. Output plan is private metadata, never an auth grant.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn st_e2ee_history06_measure(
    layout: Layout,
    archive_id: *const u8,
    limits: Limits,
    owner: *const u8,
    owner_len: usize,
    metadata: Option<Metadata>,
    read: Option<FileRead>,
    cancel: Option<Cancel>,
    context: *mut c_void,
) -> ExportPlan {
    let failed = |code| ExportPlan {
        plaintext_length: 0,
        metadata_digest: [0; 32],
        status: code,
    };
    if archive_id.is_null()
        || limits.protocol().is_err()
        || owner.is_null()
        || owner_len == 0
        || owner_len > 128
        || metadata.is_none()
        || read.is_none()
        || cancel.is_none()
    {
        return failed(1);
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: caller guarantees the checked live owner range.
        let archive_id = unsafe { *archive_id.cast::<[u8; 16]>() };
        let owner = std::str::from_utf8(unsafe { std::slice::from_raw_parts(owner, owner_len) })
            .map_err(|_| Error::Input)?;
        crate::restore::validate_history_owner(owner)?;
        let flag = AtomicBool::new(false);
        let mut source = BorrowedSource {
            metadata: metadata.ok_or(Error::Input)?,
            read: read.ok_or(Error::Input)?,
            cancel: cancel.ok_or(Error::Input)?,
            context,
            flag: &flag,
            limits,
        };
        export::measure(&mut source, layout, archive_id, limits, owner, &flag)
    });
    match result {
        Ok(Ok(value)) => ExportPlan {
            plaintext_length: value.plaintext_length,
            metadata_digest: value.metadata_digest(),
            status: 0,
        },
        Ok(Err(error)) => failed(status(error)),
        _ => failed(3),
    }
}
/// # Safety
/// Same callback contract as measure; fixed readable key32,binding65,plan and
/// writable digest32, absolute private managed output path live until return.
/// This only creates an app-private ciphertext file. The caller must perform
/// its owner-bound journal/adoption transaction before showing/sharing it.
/// permit is checked before no-replace publication, but is not a global lock
/// across account invalidation; a stale return must remain an unpublished orphan.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn st_e2ee_history06_seal(
    layout: Layout,
    archive_id: *const u8,
    limits: Limits,
    owner: *const u8,
    owner_len: usize,
    plan: *const ExportPlan,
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
) -> i32 {
    if archive_id.is_null()
        || limits.protocol().is_err()
        || owner.is_null()
        || owner_len == 0
        || owner_len > 128
        || plan.is_null()
        || key.is_null()
        || binding.is_null()
        || output.is_null()
        || output_len == 0
        || output_len > 4096
        || metadata.is_none()
        || read.is_none()
        || cancel.is_none()
        || permit.is_none()
        || digest.is_null()
    {
        return 1;
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: caller guarantees all fixed-size and bounded live ranges.
        let (owner, plan, key, binding, path) = unsafe {
            (
                std::slice::from_raw_parts(owner, owner_len),
                &*plan,
                &*key.cast::<[u8; 32]>(),
                &*binding.cast::<[u8; 65]>(),
                std::slice::from_raw_parts(output, output_len),
            )
        };
        let archive_id = unsafe { *archive_id.cast::<[u8; 16]>() };
        if plan.status != 0 {
            return Err(Error::Input);
        }
        let owner = std::str::from_utf8(owner).map_err(|_| Error::Input)?;
        crate::restore::validate_history_owner(owner)?;
        let measurement =
            export::Measurement::from_parts(plan.plaintext_length, plan.metadata_digest)?;
        let flag = AtomicBool::new(false);
        let cancel = cancel.ok_or(Error::Input)?;
        let permit = permit.ok_or(Error::Input)?;
        let mut source = BorrowedSource {
            metadata: metadata.ok_or(Error::Input)?,
            read: read.ok_or(Error::Input)?,
            cancel,
            context,
            flag: &flag,
            limits,
        };
        crate::files::write_encrypted_output(
            Path::new(std::ffi::OsStr::from_bytes(path)),
            |file| {
                export::seal_snapshot(
                    &mut source,
                    file,
                    layout,
                    archive_id,
                    limits,
                    owner,
                    &measurement,
                    key,
                    &Binding(*binding),
                    &flag,
                )
                .map(|_| ())
            },
            &mut || cancel(context) != 0,
            || callback_result(permit(context), &flag),
        )
    });
    match result {
        Ok(Ok(value)) => {
            unsafe {
                std::ptr::copy_nonoverlapping(value.as_ptr(), digest, 32);
            }
            0
        }
        Ok(Err(error)) => status(error),
        _ => 3,
    }
}

type Event = extern "C" fn(u8, *const u8, usize, *mut c_void) -> i32;
struct Sink<'a> {
    event: Event,
    cancel: Cancel,
    context: *mut c_void,
    flag: &'a AtomicBool,
}
impl Sink<'_> {
    fn emit(&self, event: u8, bytes: &[u8]) -> Result<()> {
        if (self.cancel)(self.context) != 0 {
            self.flag.store(true, Ordering::Release);
            return Err(Error::Cancelled);
        }
        callback_result(
            (self.event)(event, bytes.as_ptr(), bytes.len(), self.context),
            self.flag,
        )
    }
}
impl HistorySink for Sink<'_> {
    fn conversation(&mut self, value: &HistoryConversation) -> Result<()> {
        let bytes = SensitiveBuffer(value.encode_to_vec());
        self.emit(7, &bytes.0)
    }
    fn message(&mut self, value: &History06Message) -> Result<()> {
        let bytes = SensitiveBuffer(value.encode_to_vec());
        self.emit(1, &bytes.0)
    }
    fn file_begin(&mut self, value: &FileReference, presence: Presence, length: u64) -> Result<()> {
        let mut bytes = SensitiveBuffer(Vec::new());
        for id in [value.thread_id.as_bytes(), value.message_id.as_bytes()] {
            bytes.0.push(id.len() as u8);
            bytes.0.extend_from_slice(id);
        }
        bytes.0.push(value.kind);
        bytes.0.push(value.reference.len() as u8);
        bytes.0.extend_from_slice(&value.reference);
        bytes.0.push(presence as u8);
        bytes.0.extend_from_slice(&length.to_be_bytes());
        self.emit(2, &bytes.0)
    }
    fn file_chunk(&mut self, bytes: &[u8]) -> Result<()> {
        self.emit(3, bytes)
    }
    fn file_end(&mut self) -> Result<()> {
        self.emit(4, &[])
    }
}
impl StagingSink for Sink<'_> {
    fn begin(&mut self) -> Result<()> {
        self.emit(0, &[])
    }
    fn commit(&mut self, _: &crate::history06_archive::Counts) -> Result<()> {
        self.emit(5, &[])
    }
    fn abort(&mut self) {
        let _ = (self.event)(6, std::ptr::null(), 0, self.context);
    }
}
/// # Safety
/// Same bounded borrowed inputs/callback lease as history05. limits is explicit
/// caller policy. Only06 is accepted. event1 is canonical06, kinds4/5 legacy.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn st_e2ee_history06_restore_staged(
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
) -> i32 {
    if limits.protocol().is_err()
        || key.is_null()
        || binding.is_null()
        || input.is_null()
        || digest.is_null()
        || owner.is_null()
        || input_len == 0
        || input_len > 4096
        || owner_len == 0
        || owner_len > 128
        || event.is_none()
        || cancel.is_none()
    {
        return 1;
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: caller guarantees fixed and validated variable readable ranges.
        let (key, binding, path, digest, owner) = unsafe {
            (
                &*key.cast::<[u8; 32]>(),
                &*binding.cast::<[u8; 65]>(),
                std::slice::from_raw_parts(input, input_len),
                &*digest.cast::<[u8; 32]>(),
                std::slice::from_raw_parts(owner, owner_len),
            )
        };
        let owner = std::str::from_utf8(owner).map_err(|_| Error::Input)?;
        let flag = AtomicBool::new(false);
        let mut sink = Sink {
            event: event.ok_or(Error::Input)?,
            cancel: cancel.ok_or(Error::Input)?,
            context,
            flag: &flag,
        };
        let source = crate::files::open_input(Path::new(std::ffi::OsStr::from_bytes(path)))?;
        crate::history06_archive::restore_stream(
            source,
            &mut sink,
            key,
            &Binding(*binding),
            total,
            digest,
            &flag,
            owner,
            limits,
        )
        .map(|_| ())
    });
    match result {
        Ok(Ok(())) => 0,
        Ok(Err(error)) => status(error),
        _ => 3,
    }
}

fn history_buffer(bytes: Vec<u8>, status: i32) -> crate::ffi_history::HistoryBuffer {
    if status != 0 {
        return crate::ffi_history::HistoryBuffer {
            ptr: std::ptr::null_mut(),
            len: 0,
            status,
        };
    }
    let mut bytes = bytes.into_boxed_slice();
    let value = crate::ffi_history::HistoryBuffer {
        ptr: bytes.as_mut_ptr(),
        len: bytes.len(),
        status,
    };
    std::mem::forget(bytes);
    value
}
/// # Safety
/// Borrow input until return; output private JSON/PB returned once unchanged to
/// st_e2ee_history_free. Bounded JSON construction, no raw private Deserialize.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_history06_transcode(
    mode: u8,
    limits: Limits,
    input: *const u8,
    len: usize,
) -> crate::ffi_history::HistoryBuffer {
    if mode > 1
        || limits.protocol().is_err()
        || input.is_null()
        || len == 0
        || len > crate::history06_json::MAX_JSON
    {
        return history_buffer(Vec::new(), 1);
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: caller guarantees the validated borrowed input range.
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        let value = if mode == 0 {
            History06Message::decode_canonical(bytes, limits.protocol()?)
                .map_err(|_| Error::Rejected)?
        } else {
            crate::history06_json::decode(bytes, limits)?
        };
        if mode == 0 {
            crate::sensitive_json::encode(&value, crate::history06_json::MAX_JSON)
        } else {
            Ok(value.encode_to_vec())
        }
    });
    match result {
        Ok(Ok(bytes)) => history_buffer(bytes, 0),
        Ok(Err(error)) => history_buffer(Vec::new(), status(error)),
        _ => history_buffer(Vec::new(), 3),
    }
}
struct VerifySink<'a> {
    cancel: Cancel,
    context: *mut c_void,
    flag: &'a AtomicBool,
}
impl VerifySink<'_> {
    fn poll(&self) -> Result<()> {
        if (self.cancel)(self.context) != 0 {
            self.flag.store(true, Ordering::Release);
            return Err(Error::Cancelled);
        }
        Ok(())
    }
}
impl HistorySink for VerifySink<'_> {
    fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
        self.poll()
    }
    fn message(&mut self, _: &History06Message) -> Result<()> {
        self.poll()
    }
    fn file_begin(&mut self, _: &FileReference, _: Presence, _: u64) -> Result<()> {
        self.poll()
    }
    fn file_chunk(&mut self, _: &[u8]) -> Result<()> {
        self.poll()
    }
    fn file_end(&mut self) -> Result<()> {
        self.poll()
    }
}
impl StagingSink for VerifySink<'_> {
    fn begin(&mut self) -> Result<()> {
        self.poll()
    }
    fn commit(&mut self, _: &crate::history06_archive::Counts) -> Result<()> {
        self.poll()
    }
    fn abort(&mut self) {}
}
/// # Safety
/// Same fixed/bounded borrowed ranges as05 verify; private STBKUP01/schema06
/// wrapper only, no plaintext callback/file or DB publication.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn st_e2ee_history06_verify_prepared(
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
) -> i32 {
    if limits.protocol().is_err()
        || key.is_null()
        || binding.is_null()
        || input.is_null()
        || digest.is_null()
        || owner.is_null()
        || input_len == 0
        || input_len > 4096
        || owner_len != 32
        || cancel.is_none()
    {
        return 1;
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: caller guarantees fixed and validated variable borrowed ranges.
        let (key, binding, path, digest, owner) = unsafe {
            (
                &*key.cast::<[u8; 32]>(),
                &*binding.cast::<[u8; 65]>(),
                std::slice::from_raw_parts(input, input_len),
                &*digest.cast::<[u8; 32]>(),
                std::slice::from_raw_parts(owner, owner_len),
            )
        };
        let owner = std::str::from_utf8(owner).map_err(|_| Error::Input)?;
        if !owner
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        {
            return Err(Error::Input);
        }
        for index in 0..16 {
            if u8::from_str_radix(&owner[index * 2..index * 2 + 2], 16).map_err(|_| Error::Input)?
                != binding[index + 1]
            {
                return Err(Error::Rejected);
            }
        }
        if (cancel.ok_or(Error::Input)?)(context) != 0 {
            return Err(Error::Cancelled);
        }
        let length = crate::prepared_archive::cipher_length(total)?;
        let mut source = crate::files::open_input(Path::new(std::ffi::OsStr::from_bytes(path)))?;
        if source.metadata()?.len() != length.checked_add(125).ok_or(Error::Input)? {
            return Err(Error::Rejected);
        }
        let mut header = [0u8; 125];
        std::io::Read::read_exact(&mut source, &mut header)?;
        if &header[..8] != b"STBKUP01"
            || header[8..12] != [1, 6, binding[0], 0]
            || header[12..77] != *binding
            || header[77..85] != total.to_be_bytes()
            || header[85..93] != length.to_be_bytes()
            || header[93..125] != *digest
        {
            return Err(Error::Rejected);
        }
        let flag = AtomicBool::new(false);
        let mut sink = VerifySink {
            cancel: cancel.ok_or(Error::Input)?,
            context,
            flag: &flag,
        };
        crate::history06_archive::restore_stream(
            source,
            &mut sink,
            key,
            &Binding(*binding),
            total,
            digest,
            &flag,
            owner,
            limits,
        )
        .map(|_| ())
    });
    match result {
        Ok(Ok(())) => 0,
        Ok(Err(error)) => status(error),
        _ => 3,
    }
}
