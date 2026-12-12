/*
 * chrono-protocol
 * ffi_history_restore.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! STHIST04 private staging callbacks, never active-row incremental publication.
use crate::ffi::{status_of, Status};
use crate::{
    archive::Presence,
    history_archive::{Counts, FileReference, HistoryMessage, HistorySink},
    restore::HistoryStagingSink,
    Binding, Error, Result, SensitiveBuffer,
};
use prost::Message;
use std::{
    ffi::c_void,
    os::unix::ffi::OsStrExt,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
type Event = extern "C" fn(u8, *const u8, usize, *mut c_void) -> i32;
type Cancel = extern "C" fn(*mut c_void) -> u8;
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
        match Status::from_callback((self.event)(
            event,
            bytes.as_ptr(),
            bytes.len(),
            self.context,
        )) {
            Status::Ok => Ok(()),
            Status::Cancelled => {
                self.flag.store(true, Ordering::Release);
                Err(Error::Cancelled)
            }
            Status::Input
            | Status::Rejected
            | Status::Io
            | Status::DestinationExists
            | Status::Provider => Err(Error::Io),
        }
    }
}
impl HistorySink for Sink<'_> {
    fn message(&mut self, message: &HistoryMessage) -> Result<()> {
        let data = SensitiveBuffer(message.encode_to_vec());
        self.emit(1, &data.0)
    }
    fn file_begin(
        &mut self,
        reference: &FileReference,
        presence: Presence,
        length: u64,
    ) -> Result<()> {
        let mut data = SensitiveBuffer(Vec::new());
        for id in [
            reference.thread_id.as_bytes(),
            reference.message_id.as_bytes(),
        ] {
            data.0.push(id.len() as u8);
            data.0.extend_from_slice(id);
        }
        data.0.push(reference.kind as u8);
        data.0.push(reference.reference.len() as u8);
        data.0.extend_from_slice(&reference.reference);
        data.0.push(presence as u8);
        data.0.extend_from_slice(&length.to_be_bytes());
        self.emit(2, &data.0)
    }
    fn file_chunk(&mut self, bytes: &[u8]) -> Result<()> {
        self.emit(3, bytes)
    }
    fn file_end(&mut self) -> Result<()> {
        self.emit(4, &[])
    }
}
impl HistoryStagingSink for Sink<'_> {
    fn begin(&mut self) -> Result<()> {
        self.emit(0, &[])
    }
    fn commit(&mut self, _: &Counts) -> Result<()> {
        self.emit(5, &[])
    }
    fn abort(&mut self) {
        let _ = (self.event)(6, std::ptr::null(), 0, self.context);
    }
}
impl crate::history_roster_archive::HistorySink for Sink<'_> {
    fn conversation(
        &mut self,
        value: &crate::history_roster_archive::HistoryConversation,
    ) -> Result<()> {
        let bytes = SensitiveBuffer(value.encode_to_vec());
        self.emit(7, &bytes.0)
    }
}
/// # Safety
/// Input fixed key/digest32, binding65 and bounded source/owner ranges remain
/// live and unchanged until return. Callbacks/context synchronous caller worker,
/// borrowed buffers only inside callback; no throw/reentry. Commit is atomic,
/// fresh-device/generation-bound and abort may remove only this operation.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn st_e2ee_history_restore_staged(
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
    // SAFETY: this entry point forwards its exact documented input contract.
    unsafe {
        restore_staged_impl(
            false, key, binding, input, input_len, total, digest, owner, owner_len, event, cancel,
            context,
        )
    }
}
/// # Safety
/// Same lifetime, buffer and fresh-generation contract as the strict04 entry.
/// Only STHIST05 is accepted; event7 carries canonical private roster metadata.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn st_e2ee_history05_restore_staged(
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
    // SAFETY: this entry point forwards its exact documented input contract.
    unsafe {
        restore_staged_impl(
            true, key, binding, input, input_len, total, digest, owner, owner_len, event, cancel,
            context,
        )
    }
}
#[allow(clippy::too_many_arguments)]
unsafe fn restore_staged_impl(
    roster: bool,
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
    if key.is_null()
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
        return Status::Input.code();
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: documented live fixed-size and validated variable input ranges.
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
        if roster {
            return crate::restore::restore_roster_history_stream(
                source,
                &mut sink,
                key,
                &Binding(*binding),
                total,
                digest,
                &flag,
                owner,
            )
            .map(|_| ());
        }
        crate::restore::restore_history_stream(
            source,
            &mut sink,
            key,
            &Binding(*binding),
            total,
            digest,
            &flag,
            owner,
        )
        .map(|_| ())
    });
    status_of(&result, Status::of_restore).code()
}
