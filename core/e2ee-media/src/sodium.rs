/*
 * chrono-protocol
 * sodium.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Minimal unsafe boundary to unmodified libsodium. No nonce or cipher implementation.
use crate::{Error, Result};
use std::ffi::{c_char, c_int, c_void, CStr};

unsafe extern "C" {
    fn sodium_init() -> c_int;
    fn sodium_version_string() -> *const c_char;
    fn sodium_memzero(p: *mut c_void, len: usize);
    fn randombytes_buf(p: *mut c_void, len: usize);
    fn crypto_secretstream_xchacha20poly1305_statebytes() -> usize;
    fn crypto_secretstream_xchacha20poly1305_init_push(
        s: *mut c_void,
        h: *mut u8,
        k: *const u8,
    ) -> c_int;
    fn crypto_secretstream_xchacha20poly1305_init_pull(
        s: *mut c_void,
        h: *const u8,
        k: *const u8,
    ) -> c_int;
    fn crypto_secretstream_xchacha20poly1305_push(
        s: *mut c_void,
        c: *mut u8,
        clen: *mut u64,
        m: *const u8,
        mlen: u64,
        ad: *const u8,
        adlen: u64,
        tag: u8,
    ) -> c_int;
    fn crypto_secretstream_xchacha20poly1305_pull(
        s: *mut c_void,
        m: *mut u8,
        mlen: *mut u64,
        tag: *mut u8,
        c: *const u8,
        clen: u64,
        ad: *const u8,
        adlen: u64,
    ) -> c_int;
    fn crypto_kdf_derive_from_key(
        out: *mut u8,
        len: usize,
        id: u64,
        ctx: *const c_char,
        master: *const u8,
    ) -> c_int;
    fn crypto_hash_sha256_statebytes() -> usize;
    fn crypto_hash_sha256_init(state: *mut c_void) -> c_int;
    fn crypto_hash_sha256_update(state: *mut c_void, input: *const u8, len: u64) -> c_int;
    fn crypto_hash_sha256_final(state: *mut c_void, out: *mut u8) -> c_int;
    fn crypto_verify_32(left: *const u8, right: *const u8) -> c_int;
}

#[repr(align(16))]
pub struct Digest([u8; 256]);
impl Drop for Digest {
    fn drop(&mut self) {
        wipe(&mut self.0)
    }
}
impl Digest {
    pub fn new() -> Result<Self> {
        init()?;
        let mut state = Self([0; 256]);
        // SAFETY: SDK size check, aligned uniquely writable state.
        if unsafe { crypto_hash_sha256_statebytes() } > 256
            || unsafe { crypto_hash_sha256_init(state.0.as_mut_ptr().cast()) } != 0
        {
            return Err(Error::Provider);
        }
        Ok(state)
    }
    pub fn update(&mut self, bytes: &[u8]) -> Result<()> {
        // SAFETY: initialized state and valid input slice.
        if unsafe {
            crypto_hash_sha256_update(
                self.0.as_mut_ptr().cast(),
                bytes.as_ptr(),
                bytes.len() as u64,
            )
        } != 0
        {
            return Err(Error::Provider);
        }
        Ok(())
    }
    pub fn finish(mut self) -> Result<[u8; 32]> {
        let mut out = [0; 32];
        // SAFETY: initialized state and exactly 32-byte writable output.
        if unsafe { crypto_hash_sha256_final(self.0.as_mut_ptr().cast(), out.as_mut_ptr()) } != 0 {
            return Err(Error::Provider);
        }
        Ok(out)
    }
}
pub fn digest_equal(left: &[u8; 32], right: &[u8; 32]) -> bool {
    // SAFETY: both inputs exactly 32 readable bytes; constant time SDK comparison.
    unsafe { crypto_verify_32(left.as_ptr(), right.as_ptr()) == 0 }
}

pub fn init() -> Result<()> {
    // SAFETY: SDK has static version string and sodium_init is thread safe.
    unsafe {
        if sodium_init() < 0
            || CStr::from_ptr(sodium_version_string()).to_bytes() != b"1.0.22"
            || crypto_secretstream_xchacha20poly1305_statebytes() > 64
        {
            return Err(Error::Provider);
        }
    }
    Ok(())
}

pub fn random(out: &mut [u8]) -> Result<()> {
    init()?;
    // SAFETY: valid writable output for exactly its length, SDK CSPRNG.
    unsafe { randombytes_buf(out.as_mut_ptr().cast(), out.len()) };
    Ok(())
}

pub fn wipe(out: &mut [u8]) {
    // SAFETY: owned slice is writable. SDK prevents optimizer elision.
    unsafe { sodium_memzero(out.as_mut_ptr().cast(), out.len()) };
}

/// Recovery master is 256 random bits; never a password/PIN. No custom KDF.
pub fn archive_key(master: &[u8; 32]) -> Result<[u8; 32]> {
    init()?;
    let mut key = [0; 32];
    // SAFETY: 32-byte input/output and exact SDK 8-byte context.
    let result = unsafe {
        crypto_kdf_derive_from_key(
            key.as_mut_ptr(),
            32,
            1,
            b"STARCHV1".as_ptr().cast(),
            master.as_ptr(),
        )
    };
    if result != 0 {
        wipe(&mut key);
        return Err(Error::Provider);
    }
    Ok(key)
}

#[repr(align(16))]
pub struct State([u8; 64]);
impl Drop for State {
    fn drop(&mut self) {
        wipe(&mut self.0)
    }
}
impl State {
    pub fn seal(key: &[u8; 32]) -> Result<(Self, [u8; 24])> {
        init()?;
        let mut state = Self([0; 64]);
        let mut header = [0; 24];
        // SAFETY: storage >= runtime statebytes, correctly aligned, exact key/header sizes.
        if unsafe {
            crypto_secretstream_xchacha20poly1305_init_push(
                state.0.as_mut_ptr().cast(),
                header.as_mut_ptr(),
                key.as_ptr(),
            )
        } != 0
        {
            return Err(Error::Provider);
        }
        Ok((state, header))
    }
    pub fn open(key: &[u8; 32], header: &[u8; 24]) -> Result<Self> {
        init()?;
        let mut state = Self([0; 64]);
        // SAFETY: as seal, header exactly SDK size.
        if unsafe {
            crypto_secretstream_xchacha20poly1305_init_pull(
                state.0.as_mut_ptr().cast(),
                header.as_ptr(),
                key.as_ptr(),
            )
        } != 0
        {
            return Err(Error::Rejected);
        }
        Ok(state)
    }
    pub fn push(
        &mut self,
        input: &[u8],
        ad: &[u8],
        final_record: bool,
        output: &mut [u8],
    ) -> Result<usize> {
        if output.len() < input.len() + 17 {
            return Err(Error::Input);
        }
        let mut len = 0;
        // SAFETY: output capacity includes SDK overhead, valid nonoverlapping slices.
        let result = unsafe {
            crypto_secretstream_xchacha20poly1305_push(
                self.0.as_mut_ptr().cast(),
                output.as_mut_ptr(),
                &mut len,
                input.as_ptr(),
                input.len() as u64,
                ad.as_ptr(),
                ad.len() as u64,
                if final_record { 3 } else { 0 },
            )
        };
        if result != 0 || len != (input.len() + 17) as u64 {
            return Err(Error::Provider);
        }
        Ok(len as usize)
    }
    pub fn pull(&mut self, input: &[u8], ad: &[u8], output: &mut [u8]) -> Result<(usize, bool)> {
        if input.len() < 17 || output.len() < input.len() - 17 {
            return Err(Error::Input);
        }
        let mut len = 0;
        let mut tag = 0;
        // SAFETY: exact SDK overhead checked, output bounded by input.
        let result = unsafe {
            crypto_secretstream_xchacha20poly1305_pull(
                self.0.as_mut_ptr().cast(),
                output.as_mut_ptr(),
                &mut len,
                &mut tag,
                input.as_ptr(),
                input.len() as u64,
                ad.as_ptr(),
                ad.len() as u64,
            )
        };
        if result != 0 || len != (input.len() - 17) as u64 || (tag != 0 && tag != 3) {
            return Err(Error::Rejected);
        }
        Ok((len as usize, tag == 3))
    }
}
