/*
 * chrono-protocol
 * ffi.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use crate::{Binding, Error, Purpose};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

fn status(result: std::thread::Result<crate::Result<()>>) -> i32 {
    match result {
        Ok(Ok(())) => 0,
        Ok(Err(Error::Input)) => 1,
        Ok(Err(Error::Rejected)) => 2,
        Ok(Err(Error::DestinationExists)) => 4,
        Ok(Err(Error::Provider)) => 5,
        Ok(Err(Error::Cancelled)) => 6,
        _ => 3,
    }
}

/// # Safety
/// Pointers must be live, readable for their stated length, nonoverlapping with mutable native state.
/// Key must contain 32 bytes, binding 65. Paths are byte strings without NUL; maximum 4096 bytes.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_media_transform(
    mode: u8,
    purpose: u8,
    key: *const u8,
    binding: *const u8,
    input: *const u8,
    input_len: usize,
    output: *const u8,
    output_len: usize,
    total: u64,
) -> i32 {
    if key.is_null()
        || binding.is_null()
        || input.is_null()
        || output.is_null()
        || input_len == 0
        || output_len == 0
        || input_len > 4096
        || output_len > 4096
        || mode > 1
        || purpose > 1
    {
        return 1;
    }
    status(std::panic::catch_unwind(|| {
        // SAFETY: caller must uphold the documented ABI pointer contract, lengths prevalidated.
        let (key, binding, input, output) = unsafe {
            (
                &*key.cast::<[u8; 32]>(),
                &*binding.cast::<[u8; 65]>(),
                std::slice::from_raw_parts(input, input_len),
                std::slice::from_raw_parts(output, output_len),
            )
        };
        crate::transform_file(
            Path::new(std::ffi::OsStr::from_bytes(input)),
            Path::new(std::ffi::OsStr::from_bytes(output)),
            key,
            &Binding(*binding),
            if purpose == 0 {
                Purpose::Media
            } else {
                Purpose::Archive
            },
            total,
            mode == 1,
        )
    }))
}

/// # Safety
/// `master` is readable for 32 bytes and `out` writable for 32 bytes; no overlap.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_archive_key(master: *const u8, out: *mut u8) -> i32 {
    if master.is_null() || out.is_null() {
        return 1;
    }
    status(std::panic::catch_unwind(|| {
        // SAFETY: documented readable 32-byte input.
        let master = unsafe { &*master.cast::<[u8; 32]>() };
        let mut derived = crate::archive_key(master)?;
        // SAFETY: documented writable, nonoverlapping 32-byte output.
        unsafe { std::ptr::copy_nonoverlapping(derived.as_ptr(), out, 32) };
        crate::sodium::wipe(&mut derived);
        Ok(())
    }))
}

/// # Safety
/// Same pointer contract as transform; digest is writable32B for seal/readable32B for open.
/// On seal success it contains ciphertext SHA256. For open it must be from authenticated manifest.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_media_transform_verified(
    mode: u8,
    purpose: u8,
    key: *const u8,
    binding: *const u8,
    input: *const u8,
    input_len: usize,
    output: *const u8,
    output_len: usize,
    total: u64,
    digest: *mut u8,
) -> i32 {
    if digest.is_null()
        || key.is_null()
        || binding.is_null()
        || input.is_null()
        || output.is_null()
        || input_len == 0
        || output_len == 0
        || input_len > 4096
        || output_len > 4096
        || mode > 1
        || purpose > 1
    {
        return 1;
    }
    status(std::panic::catch_unwind(|| {
        // SAFETY: caller contract, fixed-size readable key/binding/digest and prechecked path lengths.
        let (key, binding, input, output) = unsafe {
            (
                &*key.cast::<[u8; 32]>(),
                &*binding.cast::<[u8; 65]>(),
                std::slice::from_raw_parts(input, input_len),
                std::slice::from_raw_parts(output, output_len),
            )
        };
        let wanted = if mode == 1 {
            Some(unsafe { &*digest.cast::<[u8; 32]>() })
        } else {
            None
        };
        let result = crate::transform_file_verified(
            Path::new(std::ffi::OsStr::from_bytes(input)),
            Path::new(std::ffi::OsStr::from_bytes(output)),
            key,
            &Binding(*binding),
            if purpose == 0 {
                Purpose::Media
            } else {
                Purpose::Archive
            },
            total,
            mode == 1,
            wanted,
        )?;
        if mode == 0 {
            // SAFETY: documented writable output and source is an independent stack buffer.
            unsafe { std::ptr::copy_nonoverlapping(result.as_ptr(), digest, 32) };
        }
        Ok(())
    }))
}

/// # Safety
/// Same verified ABI contract. Callback/context stay live until this synchronous call returns.
/// Callback is invoked on the native worker, must be thread-safe, nonthrowing and not reenter it.
#[no_mangle]
pub unsafe extern "C" fn st_e2ee_media_transform_verified_cancellable(
    mode: u8,
    purpose: u8,
    key: *const u8,
    binding: *const u8,
    input: *const u8,
    input_len: usize,
    output: *const u8,
    output_len: usize,
    total: u64,
    digest: *mut u8,
    should_cancel: Option<extern "C" fn(*mut std::ffi::c_void) -> u8>,
    context: *mut std::ffi::c_void,
) -> i32 {
    if digest.is_null()
        || key.is_null()
        || binding.is_null()
        || input.is_null()
        || output.is_null()
        || input_len == 0
        || output_len == 0
        || input_len > 4096
        || output_len > 4096
        || mode > 1
        || purpose > 1
        || should_cancel.is_none()
    {
        return 1;
    }
    status(std::panic::catch_unwind(|| {
        // SAFETY: documented pointer contract and prevalidated fixed lengths.
        let (key, binding, input, output) = unsafe {
            (
                &*key.cast::<[u8; 32]>(),
                &*binding.cast::<[u8; 65]>(),
                std::slice::from_raw_parts(input, input_len),
                std::slice::from_raw_parts(output, output_len),
            )
        };
        let wanted = if mode == 1 {
            Some(unsafe { &*digest.cast::<[u8; 32]>() })
        } else {
            None
        };
        let callback = should_cancel.ok_or(Error::Input)?;
        let result = crate::transform_file_cancellable(
            Path::new(std::ffi::OsStr::from_bytes(input)),
            Path::new(std::ffi::OsStr::from_bytes(output)),
            key,
            &Binding(*binding),
            if purpose == 0 {
                Purpose::Media
            } else {
                Purpose::Archive
            },
            total,
            mode == 1,
            wanted,
            &mut || callback(context) != 0,
        )?;
        if mode == 0 {
            // SAFETY: writable32-byte nonoverlapping output as documented.
            unsafe { std::ptr::copy_nonoverlapping(result.as_ptr(), digest, 32) };
        }
        Ok(())
    }))
}
