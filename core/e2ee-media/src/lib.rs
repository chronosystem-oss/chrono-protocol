/*
 * chrono-protocol
 * lib.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Isolated media/archive stream adapter. No product adoption or UI claim.
#![deny(unsafe_op_in_unsafe_fn)]
pub mod archive;
mod cancel;
mod ffi;
mod ffi_history;
mod ffi_history06;
mod ffi_history_export;
mod ffi_history_restore;
mod ffi_prepared;
mod ffi_restore;
mod files;
pub mod history06_archive;
pub mod history06_export;
mod history06_json;
pub mod history_archive;
pub mod history_export;
pub mod history_roster_archive;
pub mod prepared_archive;
pub mod restore;
mod sensitive_json;
mod sodium;
mod stream_pipe;
pub use files::{transform_file, transform_file_cancellable, transform_file_verified};
pub use sodium::{archive_key, random};
use std::io::{Read, Write};

pub const CHUNK: usize = 1024 * 1024;
pub const MEDIA_LIMIT: u64 = 10 * 1024 * 1024;
/// Experiment ceiling only; product backup quota/cost/retention remains a release decision.
pub const ARCHIVE_LIMIT: u64 = 64 * 1024 * 1024 * 1024;
const HEADER: usize = 44;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Input,
    Provider,
    Rejected,
    Io,
    DestinationExists,
    Cancelled,
}
pub type Result<T> = std::result::Result<T, Error>;
impl From<std::io::Error> for Error {
    fn from(_: std::io::Error) -> Self {
        Self::Io
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Purpose {
    Media = 0,
    Archive = 1,
}
impl Purpose {
    fn magic(self) -> &'static [u8; 8] {
        match self {
            Self::Media => b"STMEDIA1",
            Self::Archive => b"STARCHV1",
        }
    }
    fn limit(self) -> u64 {
        match self {
            Self::Media => MEDIA_LIMIT,
            Self::Archive => ARCHIVE_LIMIT,
        }
    }
}

/// Canonical bytes: environment(1), owner/thread/logical/representation IDs(16 each).
/// Caller must obtain this and expected size from the authenticated MLS manifest.
pub struct Binding(pub [u8; 65]);
impl Binding {
    pub fn validate(&self) -> Result<()> {
        if !(1..=3).contains(&self.0[0])
            || self.0[1..]
                .as_chunks::<16>()
                .0
                .iter()
                .any(|id| id.iter().all(|b| *b == 0))
        {
            return Err(Error::Input);
        }
        Ok(())
    }
}

struct SensitiveBuffer(Vec<u8>);
impl Drop for SensitiveBuffer {
    fn drop(&mut self) {
        sodium::wipe(&mut self.0)
    }
}

fn aad(header: &[u8; HEADER], binding: &Binding, index: u64) -> [u8; HEADER + 65 + 8] {
    let mut result = [0; HEADER + 65 + 8];
    result[..HEADER].copy_from_slice(header);
    result[HEADER..HEADER + 65].copy_from_slice(&binding.0);
    result[HEADER + 65..].copy_from_slice(&index.to_be_bytes());
    result
}

fn checked_length(purpose: Purpose, expected: u64, binding: &Binding) -> Result<()> {
    binding.validate()?;
    if expected > purpose.limit() {
        return Err(Error::Input);
    }
    Ok(())
}

/// Streaming primitive writes only to a private staging writer. Never expose it before success.
pub fn seal<R: Read, W: Write>(
    mut input: R,
    mut output: W,
    key: &[u8; 32],
    binding: &Binding,
    purpose: Purpose,
    expected: u64,
) -> Result<()> {
    checked_length(purpose, expected, binding)?;
    let (mut state, sdk_header) = sodium::State::seal(key)?;
    let mut header = [0; HEADER];
    header[..8].copy_from_slice(purpose.magic());
    header[8..12].copy_from_slice(&(CHUNK as u32).to_be_bytes());
    header[12..20].copy_from_slice(&expected.to_be_bytes());
    header[20..].copy_from_slice(&sdk_header);
    output.write_all(&header)?;
    let mut plain = SensitiveBuffer(vec![0; CHUNK]);
    let mut cipher = vec![0; CHUNK + 17];
    let mut remaining = expected;
    let mut index = 0;
    loop {
        let size = remaining.min(CHUNK as u64) as usize;
        // size <= CHUNK == plain.0.len(), so this get_mut never fails.
        let plain_chunk = plain.0.get_mut(..size).ok_or(Error::Input)?;
        input.read_exact(plain_chunk)?;
        remaining -= size as u64;
        let len = state.push(
            plain_chunk,
            &aad(&header, binding, index),
            remaining == 0,
            &mut cipher,
        )?;
        output.write_all(&(len as u32).to_be_bytes())?;
        // push returns at most cipher.len(); a larger value is not an honest provider result.
        output.write_all(cipher.get(..len).ok_or(Error::Provider)?)?;
        sodium::wipe(plain_chunk);
        if remaining == 0 {
            break;
        }
        index += 1;
    }
    let mut trailing = [0];
    if input.read(&mut trailing)? != 0 {
        return Err(Error::Rejected);
    }
    output.flush()?;
    Ok(())
}

/// Authentication, FINAL, exact length, exact framing and EOF must all succeed before publish.
pub fn open<R: Read, W: Write>(
    mut input: R,
    mut output: W,
    key: &[u8; 32],
    binding: &Binding,
    purpose: Purpose,
    expected: u64,
) -> Result<()> {
    checked_length(purpose, expected, binding)?;
    let mut header = [0; HEADER];
    read_frame(&mut input, &mut header)?;
    if &header[..8] != purpose.magic()
        || header[8..12] != (CHUNK as u32).to_be_bytes()
        || header[12..20] != expected.to_be_bytes()
    {
        return Err(Error::Rejected);
    }
    let sdk_header = header[20..].try_into().map_err(|_| Error::Input)?;
    let mut state = sodium::State::open(key, sdk_header)?;
    let mut cipher = vec![0; CHUNK + 17];
    let mut plain = SensitiveBuffer(vec![0; CHUNK]);
    let mut remaining = expected;
    let mut index = 0;
    loop {
        let expected_size = remaining.min(CHUNK as u64) as usize;
        let mut encoded_len = [0; 4];
        read_frame(&mut input, &mut encoded_len)?;
        let len = u32::from_be_bytes(encoded_len) as usize;
        if len != expected_size + 17 {
            return Err(Error::Rejected);
        }
        // len == expected_size + 17 <= CHUNK + 17 == cipher.len() was checked just above.
        let cipher_frame = cipher.get_mut(..len).ok_or(Error::Rejected)?;
        read_frame(&mut input, cipher_frame)?;
        let (size, final_record) =
            state.pull(cipher_frame, &aad(&header, binding, index), &mut plain.0)?;
        remaining -= size as u64;
        if final_record != (remaining == 0) {
            return Err(Error::Rejected);
        }
        // pull returns at most plain.0.len(); a larger value is not an honest provider result.
        let plain_chunk = plain.0.get_mut(..size).ok_or(Error::Provider)?;
        output.write_all(plain_chunk)?;
        sodium::wipe(plain_chunk);
        if final_record {
            break;
        }
        index += 1;
    }
    let mut trailing = [0];
    if input.read(&mut trailing)? != 0 {
        return Err(Error::Rejected);
    }
    output.flush()?;
    Ok(())
}

/// SHA256 over ciphertext, using the same pinned provider and bounded buffer.
/// This is a transport integrity value, never a plaintext fingerprint.
pub fn ciphertext_digest<R: Read>(mut input: R) -> Result<[u8; 32]> {
    let mut hash = sodium::Digest::new()?;
    let mut buffer = SensitiveBuffer(vec![0; 8192]);
    loop {
        let n = input.read(&mut buffer.0)?;
        if n == 0 {
            break;
        }
        // A Read that reports n > buffer length is broken; treat as an I/O failure.
        hash.update(buffer.0.get(..n).ok_or(Error::Io)?)?;
    }
    hash.finish()
}

// Truncation is a framing rejection; a genuine device/read failure stays IO.
fn read_frame(input: &mut impl Read, bytes: &mut [u8]) -> Result<()> {
    input.read_exact(bytes).map_err(|error| {
        if error.kind() == std::io::ErrorKind::UnexpectedEof {
            Error::Rejected
        } else {
            Error::Io
        }
    })
}
