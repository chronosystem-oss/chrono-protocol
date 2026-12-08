/*
 * chrono-protocol
 * lib.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Public canonical framing, not identity or signature verification.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

pub mod transition;

pub const PROFILE: &str = "safetap.pairwise.olm.v2.fullmac.v1";
pub const PROTOCOL_VERSION: u16 = 1;
pub const OLM_VERSION: u8 = 2;
pub const MAX_PREKEYS: usize = 100;
pub const IDENTITY_DOMAIN: &[u8] = b"SafeTap-Pairwise-Identity-v1\0";
pub const PREKEY_DOMAIN: &[u8] = b"SafeTap-Pairwise-PrekeyBatch-v1\0";
pub const MAX_CHALLENGE_MILLISECONDS: u64 = 5 * 60 * 1000;
pub const MAX_PREKEY_MILLISECONDS: u64 = 7 * 24 * 60 * 60 * 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Expired,
    ScopeMismatch,
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CredentialBinding {
    pub environment: u8,
    pub account: [u8; 16],
    pub device: [u8; 16],
    pub identity_epoch: u64,
}
impl CredentialBinding {
    pub fn encode(&self) -> Result<Vec<u8>> {
        if !(1..=3).contains(&self.environment)
            || self.account == [0; 16]
            || self.device == [0; 16]
            || !positive_long(self.identity_epoch)
        {
            return Err(Error::InvalidInput);
        }
        let mut out = b"STIDENT1".to_vec();
        out.push(self.environment);
        out.extend(self.account);
        out.extend(self.device);
        out.extend(self.identity_epoch.to_be_bytes());
        Ok(out)
    }
    pub fn decode(input: &[u8]) -> Result<Self> {
        if input.len() != 49 || !input.starts_with(b"STIDENT1") {
            return Err(Error::InvalidInput);
        }
        let value = Self {
            environment: input[8],
            account: input[9..25].try_into().map_err(|_| Error::InvalidInput)?,
            device: input[25..41].try_into().map_err(|_| Error::InvalidInput)?,
            identity_epoch: u64::from_be_bytes(
                input[41..49].try_into().map_err(|_| Error::InvalidInput)?,
            ),
        };
        value.encode()?;
        Ok(value)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct IdentityStatement {
    pub operation_id: [u8; 16],
    pub global_head_id: [u8; 16],
    pub credential: Vec<u8>,
    pub global_head_ed: [u8; 32],
    pub profile: String,
    pub minimum_profile: String,
    pub capability_revision: u64,
    pub protocol_version: u16,
    pub sub_generation: u64,
    pub account_ed: [u8; 32],
    pub account_curve: [u8; 32],
    pub nonce: [u8; 32],
    pub expires_milliseconds: u64,
}
impl IdentityStatement {
    pub fn validate(&self) -> Result<()> {
        CredentialBinding::decode(&self.credential)?;
        if self.operation_id == [0; 16]
            || self.global_head_id == [0; 16]
            || self.global_head_ed == [0; 32]
            || self.account_ed == [0; 32]
            || self.account_curve == [0; 32]
            || self.nonce == [0; 32]
            || self.profile != PROFILE
            || self.minimum_profile != PROFILE
            || self.protocol_version != PROTOCOL_VERSION
            || self.capability_revision != 1
            || self.sub_generation != 1
            || !positive_long(self.expires_milliseconds)
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
    /// Admission only. An established session must not reapply bundle expiry
    /// as a condition for decrypting correctly delayed messages.
    pub fn validate_at(&self, now_milliseconds: u64) -> Result<()> {
        self.validate()?;
        if !positive_long(now_milliseconds) {
            return Err(Error::InvalidInput);
        }
        if self.expires_milliseconds <= now_milliseconds {
            return Err(Error::Expired);
        }
        if self.expires_milliseconds - now_milliseconds > MAX_CHALLENGE_MILLISECONDS {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut out = IDENTITY_DOMAIN.to_vec();
        out.extend(self.operation_id);
        out.extend(self.global_head_id);
        out.extend(&self.credential);
        out.extend(self.global_head_ed);
        put_profile(&mut out, &self.profile);
        put_profile(&mut out, &self.minimum_profile);
        out.extend(self.capability_revision.to_be_bytes());
        out.extend(self.protocol_version.to_be_bytes());
        out.extend(self.sub_generation.to_be_bytes());
        out.extend(self.account_ed);
        out.extend(self.account_curve);
        out.extend(self.nonce);
        out.extend(self.expires_milliseconds.to_be_bytes());
        Ok(out)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PrekeyEntry {
    pub key_id: [u8; 16],
    pub curve_key: [u8; 32],
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PrekeyBatchStatement {
    pub batch_id: [u8; 16],
    pub subidentity_id: [u8; 16],
    pub global_head_id: [u8; 16],
    pub credential: Vec<u8>,
    pub profile: String,
    pub protocol_version: u16,
    pub not_before_milliseconds: u64,
    pub not_after_milliseconds: u64,
    pub keys: Vec<PrekeyEntry>,
}
impl PrekeyBatchStatement {
    pub fn validate(&self) -> Result<()> {
        CredentialBinding::decode(&self.credential)?;
        if self.batch_id == [0; 16]
            || self.subidentity_id == [0; 16]
            || self.global_head_id == [0; 16]
            || self.profile != PROFILE
            || self.protocol_version != PROTOCOL_VERSION
            || !positive_long(self.not_before_milliseconds)
            || !positive_long(self.not_after_milliseconds)
            || self.not_after_milliseconds <= self.not_before_milliseconds
            || self.not_after_milliseconds - self.not_before_milliseconds > MAX_PREKEY_MILLISECONDS
            || self.keys.is_empty()
            || self.keys.len() > MAX_PREKEYS
            || self
                .keys
                .iter()
                .any(|k| k.key_id == [0; 16] || k.curve_key == [0; 32])
            || self
                .keys
                .windows(2)
                .any(|pair| pair[0].key_id >= pair[1].key_id)
        {
            return Err(Error::InvalidInput);
        }
        let mut publics = std::collections::BTreeSet::new();
        if self.keys.iter().any(|k| !publics.insert(k.curve_key)) {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
    pub fn validate_at(&self, now_milliseconds: u64) -> Result<()> {
        self.validate()?;
        if !positive_long(now_milliseconds) {
            return Err(Error::InvalidInput);
        }
        if now_milliseconds < self.not_before_milliseconds
            || now_milliseconds >= self.not_after_milliseconds
        {
            return Err(Error::Expired);
        }
        Ok(())
    }
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut out = PREKEY_DOMAIN.to_vec();
        out.extend(self.batch_id);
        out.extend(self.subidentity_id);
        out.extend(self.global_head_id);
        out.extend(&self.credential);
        put_profile(&mut out, &self.profile);
        out.extend(self.protocol_version.to_be_bytes());
        out.extend(self.not_before_milliseconds.to_be_bytes());
        out.extend(self.not_after_milliseconds.to_be_bytes());
        out.extend((self.keys.len() as u16).to_be_bytes());
        for key in &self.keys {
            out.extend(key.key_id);
            out.extend(key.curve_key);
        }
        Ok(out)
    }
}
fn positive_long(value: u64) -> bool {
    value > 0 && value <= i64::MAX as u64
}
fn put_profile(out: &mut Vec<u8>, profile: &str) {
    // Both callers validate the sole fixed profile before reaching this helper.
    out.extend((profile.len() as u16).to_be_bytes());
    out.extend(profile.as_bytes());
}
