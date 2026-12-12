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

/// Status codes of the C ABI (`include/safetap_e2ee_media.h`). The numbers are ABI: never renumber.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub(crate) enum Status {
    Ok = 0,
    Input = 1,
    Rejected = 2,
    /// IO failure or an uncertain outcome, including a caught panic.
    Io = 3,
    DestinationExists = 4,
    Provider = 5,
    Cancelled = 6,
}

impl Status {
    pub(crate) const fn code(self) -> i32 {
        self as i32
    }

    /// Operations that publish a destination (transform, history export): every error keeps its own status.
    pub(crate) const fn of(error: Error) -> Self {
        match error {
            Error::Input => Self::Input,
            Error::Rejected => Self::Rejected,
            Error::Io => Self::Io,
            Error::DestinationExists => Self::DestinationExists,
            Error::Provider => Self::Provider,
            Error::Cancelled => Self::Cancelled,
        }
    }

    /// Restore and prepared-verification entry points have reported an existing destination as
    /// status 3 since 1.0.0-rc.1; keep that mapping.
    pub(crate) const fn of_restore(error: Error) -> Self {
        match error {
            Error::Input => Self::Input,
            Error::Rejected => Self::Rejected,
            Error::Io | Error::DestinationExists => Self::Io,
            Error::Provider => Self::Provider,
            Error::Cancelled => Self::Cancelled,
        }
    }

    /// A host callback result: 0 continues, 6 cancels, anything else is an IO failure.
    pub(crate) fn from_callback(code: i32) -> Self {
        if code == Self::Ok.code() {
            Self::Ok
        } else if code == Self::Cancelled.code() {
            Self::Cancelled
        } else {
            Self::Io
        }
    }
}

/// Status of an operation run under `catch_unwind`; a caught panic is reported as `Io`.
pub(crate) fn status_of<T>(
    result: &std::thread::Result<crate::Result<T>>,
    map: fn(Error) -> Status,
) -> Status {
    match result {
        Ok(Ok(_)) => Status::Ok,
        Ok(Err(error)) => map(*error),
        Err(_) => Status::Io,
    }
}

fn status(result: std::thread::Result<crate::Result<()>>) -> i32 {
    status_of(&result, Status::of).code()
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
        return Status::Input.code();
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
        return Status::Input.code();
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
        return Status::Input.code();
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
        return Status::Input.code();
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

#[cfg(test)]
mod status_tests {
    use super::{status_of, Status};
    use crate::Error;

    const ERRORS: [Error; 6] = [
        Error::Input,
        Error::Rejected,
        Error::Io,
        Error::DestinationExists,
        Error::Provider,
        Error::Cancelled,
    ];

    #[test]
    fn numbers_are_the_1_0_0_rc_1_abi() {
        let codes = [
            Status::Ok,
            Status::Input,
            Status::Rejected,
            Status::Io,
            Status::DestinationExists,
            Status::Provider,
            Status::Cancelled,
        ]
        .map(Status::code);
        assert_eq!(codes, [0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn publish_and_restore_mappings_match_1_0_0_rc_1() {
        // Error order: Input, Rejected, Io, DestinationExists, Provider, Cancelled.
        assert_eq!(ERRORS.map(|e| Status::of(e).code()), [1, 2, 3, 4, 5, 6]);
        assert_eq!(
            ERRORS.map(|e| Status::of_restore(e).code()),
            [1, 2, 3, 3, 5, 6]
        );
    }

    #[test]
    fn caught_panic_is_io_and_success_is_ok() {
        let ok: std::thread::Result<crate::Result<()>> = Ok(Ok(()));
        let panicked: std::thread::Result<crate::Result<()>> = Err(Box::new("x"));
        assert_eq!(status_of(&ok, Status::of), Status::Ok);
        assert_eq!(status_of(&panicked, Status::of), Status::Io);
        assert_eq!(status_of(&panicked, Status::of_restore), Status::Io);
    }

    #[test]
    fn host_callback_codes() {
        assert_eq!(Status::from_callback(0), Status::Ok);
        assert_eq!(Status::from_callback(6), Status::Cancelled);
        for code in [-1, 1, 2, 3, 4, 5, 7, i32::MAX] {
            assert_eq!(Status::from_callback(code), Status::Io);
        }
    }
}
