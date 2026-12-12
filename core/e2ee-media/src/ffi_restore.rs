/*
 * chrono-protocol
 * ffi_restore.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Borrowed synchronous C callbacks; no platform exception crosses the ABI.
use crate::ffi::{status_of, Status};
use crate::{
    archive::{ArchiveSink, AttachmentManifest, Counts, Message, Presence},
    restore::StagingSink,
    Binding, Error, Result, SensitiveBuffer,
};
use prost::Message as ProtoMessage;
use std::{
    ffi::c_void,
    os::unix::ffi::OsStrExt,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
type Event = extern "C" fn(u8, *const u8, usize, *mut c_void) -> i32;
type Cancel = extern "C" fn(*mut c_void) -> u8;
struct CallbackSink<'a> {
    event: Event,
    cancel: Cancel,
    context: *mut c_void,
    flag: &'a AtomicBool,
}
impl CallbackSink<'_> {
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
impl ArchiveSink for CallbackSink<'_> {
    fn message(&mut self, m: &Message<'_>) -> Result<()> {
        let mut data = SensitiveBuffer(Vec::with_capacity(40 + m.body.len()));
        data.0.extend_from_slice(&m.thread);
        data.0.extend_from_slice(&m.logical);
        data.0.extend_from_slice(&m.utc_micros.to_be_bytes());
        data.0.extend_from_slice(m.body.as_bytes());
        self.emit(1, &data.0)
    }
    fn attachment(
        &mut self,
        t: &[u8; 16],
        l: &[u8; 16],
        m: &AttachmentManifest,
        p: Presence,
        preview: Option<Presence>,
    ) -> Result<()> {
        let mut data = SensitiveBuffer(Vec::with_capacity(34 + m.encoded_len()));
        data.0.extend_from_slice(t);
        data.0.extend_from_slice(l);
        data.0.push(p as u8);
        data.0.push(preview.map(|p| p as u8).unwrap_or(255));
        m.encode(&mut data.0).map_err(|_| Error::Rejected)?;
        self.emit(2, &data.0)
    }
    fn content(&mut self, preview: bool, bytes: &[u8]) -> Result<()> {
        self.emit(if preview { 4 } else { 3 }, bytes)
    }
}
impl StagingSink for CallbackSink<'_> {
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
/// # Safety
/// Fixed key/digest32/binding65 and path range must remain live until return.
/// Callback/context are live, synchronous on caller worker, no throw/reentry.
/// Buffers are borrowed only during callback; begin binds owner/generation lease.
/// Commit must atomically activate or leave no active changes; abort idempotent.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_archive_restore_staged(
    key: *const u8,
    binding: *const u8,
    input: *const u8,
    input_len: usize,
    total: u64,
    digest: *const u8,
    event: Option<Event>,
    cancel: Option<Cancel>,
    context: *mut c_void,
) -> i32 {
    if key.is_null()
        || binding.is_null()
        || input.is_null()
        || digest.is_null()
        || input_len == 0
        || input_len > 4096
        || event.is_none()
        || cancel.is_none()
    {
        return Status::Input.code();
    }
    let outcome = std::panic::catch_unwind(|| {
        // SAFETY: documented live fixed-size and validated variable-length input ranges.
        let (key, binding, path, digest) = unsafe {
            (
                &*key.cast::<[u8; 32]>(),
                &*binding.cast::<[u8; 65]>(),
                std::slice::from_raw_parts(input, input_len),
                &*digest.cast::<[u8; 32]>(),
            )
        };
        let flag = AtomicBool::new(false);
        let mut sink = CallbackSink {
            event: event.ok_or(Error::Input)?,
            cancel: cancel.ok_or(Error::Input)?,
            context,
            flag: &flag,
        };
        let source = crate::files::open_input(Path::new(std::ffi::OsStr::from_bytes(path)))?;
        crate::restore::restore_stream(
            source,
            &mut sink,
            key,
            &Binding(*binding),
            total,
            digest,
            &flag,
        )
        .map(|_| ())
    });
    status_of(&outcome, Status::of_restore).code()
}
