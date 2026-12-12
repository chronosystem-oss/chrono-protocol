/*
 * chrono-protocol
 * ffi_history_export.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Caller-worker pull callbacks, borrowed buffers, app-private ciphertext only.
use crate::ffi::Status;
use crate::{
    archive::Presence,
    history_archive::{FileReference, HistoryMessage, Kind},
    history_export::{self as export, Layout, Source},
    history_roster_archive::HistoryConversation,
    Binding, Error, Result, SensitiveBuffer,
};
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
    match Status::from_callback(code) {
        Status::Ok => Ok(()),
        Status::Cancelled => {
            flag.store(true, Ordering::Release);
            Err(Error::Cancelled)
        }
        Status::Input
        | Status::Rejected
        | Status::Io
        | Status::DestinationExists
        | Status::Provider => Err(Error::Io),
    }
}
#[repr(C)]
pub struct ExportPlan {
    pub plaintext_length: u64,
    pub metadata_digest: [u8; 32],
    pub status: i32,
}
fn status(error: Error) -> i32 {
    Status::of(error).code()
}
struct BorrowedSource<'a> {
    metadata: Metadata,
    read: FileRead,
    cancel: Cancel,
    context: *mut c_void,
    flag: &'a AtomicBool,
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
    fn message(&mut self, index: u32) -> Result<HistoryMessage> {
        HistoryMessage::decode_canonical(&self.metadata(1, index, 32768)?.0)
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
        let kind = match value.kind {
            1 => Kind::Original,
            2 => Kind::Preview,
            3 => Kind::Draft,
            _ => return Err(Error::Rejected),
        };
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
pub unsafe extern "C" fn st_e2ee_history05_measure(
    layout: Layout,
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
    if owner.is_null()
        || owner_len == 0
        || owner_len > 128
        || metadata.is_none()
        || read.is_none()
        || cancel.is_none()
    {
        return failed(Status::Input.code());
    }
    let result = std::panic::catch_unwind(|| {
        // SAFETY: caller guarantees the checked live owner range.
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
        };
        export::measure(&mut source, layout, owner, &flag)
    });
    match result {
        Ok(Ok(value)) => ExportPlan {
            plaintext_length: value.plaintext_length,
            metadata_digest: value.metadata_digest(),
            status: Status::Ok.code(),
        },
        Ok(Err(error)) => failed(status(error)),
        Err(_) => failed(Status::Io.code()),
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
pub unsafe extern "C" fn st_e2ee_history05_seal(
    layout: Layout,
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
    if owner.is_null()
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
        return Status::Input.code();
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
        };
        crate::files::write_encrypted_output(
            Path::new(std::ffi::OsStr::from_bytes(path)),
            |file| {
                export::seal_snapshot(
                    &mut source,
                    file,
                    layout,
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
            Status::Ok.code()
        }
        Ok(Err(error)) => status(error),
        Err(_) => Status::Io.code(),
    }
}
