/*
 * chrono-protocol
 * ffi_prepared.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use crate::{Binding, Error};
use std::{ffi::c_void, os::unix::ffi::OsStrExt, path::Path, sync::atomic::AtomicBool};
type Cancel = extern "C" fn(*mut c_void) -> u8;
/// # Safety
/// Fixed key/digest32 and binding65 plus bounded path/owner ranges are readable,
/// immutable and live until return. Callback/context runs synchronously on the
/// caller worker, must not throw/reenter; no private bytes are emitted.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn st_e2ee_history05_verify_prepared(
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
    if key.is_null()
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
        // SAFETY: caller provides documented fixed lengths; variable ranges checked above.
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
        let cancel = cancel.ok_or(Error::Input)?;
        crate::prepared_archive::verify(
            Path::new(std::ffi::OsStr::from_bytes(path)),
            key,
            &Binding(*binding),
            total,
            digest,
            owner,
            &AtomicBool::new(false),
            &|| cancel(context) != 0,
        )
        .map(|_| ())
    });
    match result {
        Ok(Ok(())) => 0,
        Ok(Err(Error::Input)) => 1,
        Ok(Err(Error::Rejected)) => 2,
        Ok(Err(Error::Provider)) => 5,
        Ok(Err(Error::Cancelled)) => 6,
        _ => 3,
    }
}
