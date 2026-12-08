// Created by Kimiharu Miyakoshi on 2026/10/25.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: MIT
//! Bounded PUBLIC Ed25519 parsed-point / optional NAF5 preparation cache.
//! A hit is not signature verification or identity authorization. The caller
//! still performs the original verify_strict on every message and signature.
use ed25519_dalek::{PreparedVerifyingKey, VerifyingKey};
use openmls_traits::types::{CryptoError, SignatureScheme};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

const CAPACITY: usize = 256;
const BYTE_BUDGET: usize = 3 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct CacheKey {
    scheme: u16,
    public: [u8; 32],
}
impl CacheKey {
    fn new(public: &[u8]) -> Result<Self, CryptoError> {
        Ok(Self {
            scheme: SignatureScheme::ED25519 as u16,
            public: public
                .try_into()
                .map_err(|_| CryptoError::CryptoLibraryError)?,
        })
    }
}

struct Cache {
    keys: HashMap<CacheKey, Arc<PreparedVerifyingKey>>,
    fifo: VecDeque<CacheKey>,
    // Cache-owned logical object/table bytes; Arc leases/index metadata separate.
    retained_bytes: usize,
    byte_limit: usize,
}
impl Default for Cache {
    fn default() -> Self {
        Self {
            keys: HashMap::new(),
            fifo: VecDeque::new(),
            retained_bytes: 0,
            byte_limit: BYTE_BUDGET,
        }
    }
}
impl Cache {
    fn get(&self, key: &CacheKey) -> Option<Arc<PreparedVerifyingKey>> {
        self.keys.get(key).map(Arc::clone)
    }
    fn insert(
        &mut self,
        key: CacheKey,
        value: Arc<PreparedVerifyingKey>,
    ) -> Arc<PreparedVerifyingKey> {
        // A concurrent miss may finish after another thread inserted this key.
        // Reuse its Arc; never charge/retain the duplicate table twice.
        if let Some(existing) = self.keys.get(&key) {
            return Arc::clone(existing);
        }
        let cost = value.retained_bytes();
        if cost > self.byte_limit {
            return value;
        }
        while self.keys.len() >= CAPACITY
            || self
                .retained_bytes
                .checked_add(cost)
                .is_none_or(|n| n > self.byte_limit)
        {
            let Some(oldest) = self.fifo.pop_front() else {
                return value;
            };
            if let Some(old) = self.keys.remove(&oldest) {
                self.retained_bytes = self
                    .retained_bytes
                    .checked_sub(old.retained_bytes())
                    .expect("public cache byte invariant");
            }
        }
        self.retained_bytes += cost;
        self.keys.insert(key, Arc::clone(&value));
        self.fifo.push_back(key);
        value
    }
}

fn parse(public: &[u8]) -> Result<VerifyingKey, CryptoError> {
    VerifyingKey::try_from(public).map_err(|_| CryptoError::CryptoLibraryError)
}

fn parsed_key_with(
    cache: &Mutex<Cache>,
    public: &[u8],
) -> Result<Arc<PreparedVerifyingKey>, CryptoError> {
    let key = CacheKey::new(public)?;
    match cache.lock() {
        Ok(guard) => {
            if let Some(parsed) = guard.get(&key) {
                return Ok(parsed);
            }
        }
        Err(error) => {
            drop(error);
            return parse(public)
                .map(PreparedVerifyingKey::unprepared)
                .map(Arc::new);
        }
    }
    // Never retain the cache lock while decompressing or verifying a point.
    let parsed = Arc::new(PreparedVerifyingKey::new(parse(public)?));
    if let Ok(mut guard) = cache.lock() {
        return Ok(guard.insert(key, parsed));
    }
    Ok(parsed)
}

pub(super) fn parsed_key(public: &[u8]) -> Result<Arc<PreparedVerifyingKey>, CryptoError> {
    static PUBLIC_KEYS: OnceLock<Mutex<Cache>> = OnceLock::new();
    parsed_key_with(
        PUBLIC_KEYS.get_or_init(|| Mutex::new(Cache::default())),
        public,
    )
}

#[cfg(test)]
#[path = "public_verifier_cache_tests.rs"]
mod tests;
