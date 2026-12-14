/*
 * chrono-protocol
 * compact_snapshot.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Opt-in local secret-state codec. Not MLS wire, authentication, or portable backup.
//! Default JSON writer remains separate. Never log buffers or generated key material.
use super::{Error, Result, Snapshot, MAX_SNAPSHOT};
use openmls_memory_storage::SharedMap;
use zeroize::Zeroizing;

pub(super) const MAGIC: &[u8; 8] = b"STMLSC20";
pub(super) const HEADER: usize = 20;
const VERSION: u16 = 1;
pub(super) fn has_magic(input: &[u8]) -> bool {
    input.starts_with(MAGIC)
}

pub(super) fn encode(snapshot: &Snapshot) -> Result<Vec<u8>> {
    let mut metadata = snapshot.clone();
    metadata.kv = SharedMap::default();
    let metadata = Zeroizing::new(serde_json::to_vec(&metadata).map_err(|_| Error::InvalidInput)?);
    // The serialized metadata already includes the exact pins and an empty
    // kv array. Replace those two brackets with the full logical JSON size.
    // The bound decides without reading values; only a bound above the limit
    // counts the exact size.
    metadata
        .len()
        .checked_sub(2)
        .and_then(|fixed| snapshot.kv.json_array_len_within(fixed, MAX_SNAPSHOT))
        .ok_or(Error::InvalidInput)?;
    let metadata_length = u32::try_from(metadata.len()).map_err(|_| Error::InvalidInput)?;
    let count = u32::try_from(snapshot.kv.len()).map_err(|_| Error::InvalidInput)?;
    let mut length = HEADER
        .checked_add(metadata.len())
        .ok_or(Error::InvalidInput)?;
    for (key, value) in snapshot.kv.iter() {
        u32::try_from(key.len()).map_err(|_| Error::InvalidInput)?;
        u32::try_from(value.len()).map_err(|_| Error::InvalidInput)?;
        length = length
            .checked_add(8)
            .and_then(|n| n.checked_add(key.len()))
            .and_then(|n| n.checked_add(value.len()))
            .ok_or(Error::InvalidInput)?;
        if length > MAX_SNAPSHOT {
            return Err(Error::InvalidInput);
        }
    }
    if length > MAX_SNAPSHOT {
        return Err(Error::InvalidInput);
    }
    let mut out = Zeroizing::new(Vec::with_capacity(length));
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&metadata_length.to_be_bytes());
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(&metadata);
    for (key, value) in snapshot.kv.iter() {
        out.extend_from_slice(
            &u32::try_from(key.len())
                .map_err(|_| Error::InvalidInput)?
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &u32::try_from(value.len())
                .map_err(|_| Error::InvalidInput)?
                .to_be_bytes(),
        );
        out.extend_from_slice(key);
        out.extend_from_slice(value);
    }
    Ok(std::mem::take(&mut *out))
}

struct Cursor<'a> {
    input: &'a [u8],
    position: usize,
}
impl<'a> Cursor<'a> {
    fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        let end = self
            .position
            .checked_add(length)
            .ok_or(Error::InvalidInput)?;
        let result = self
            .input
            .get(self.position..end)
            .ok_or(Error::InvalidInput)?;
        self.position = end;
        Ok(result)
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(
            self.take(2)?.try_into().map_err(|_| Error::InvalidInput)?,
        ))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(
            self.take(4)?.try_into().map_err(|_| Error::InvalidInput)?,
        ))
    }
}
/// Parses the layout without the cross-field checks; callers validate the assembled state.
pub(super) fn decode_unvalidated(input: &[u8]) -> Result<Snapshot> {
    if input.len() > MAX_SNAPSHOT {
        return Err(Error::InvalidInput);
    }
    let mut cursor = Cursor { input, position: 0 };
    if cursor.take(8)? != MAGIC || cursor.u16()? != VERSION || cursor.u16()? != 0 {
        return Err(Error::InvalidInput);
    }
    let metadata_len = usize::try_from(cursor.u32()?).map_err(|_| Error::InvalidInput)?;
    let count = usize::try_from(cursor.u32()?).map_err(|_| Error::InvalidInput)?;
    let metadata = cursor.take(metadata_len)?;
    if count > input.len().saturating_sub(cursor.position) / 8 {
        return Err(Error::InvalidInput);
    }
    let mut snapshot: Snapshot =
        serde_json::from_slice(metadata).map_err(|_| Error::InvalidInput)?;
    if !snapshot.kv.is_empty() {
        return Err(Error::InvalidInput);
    }
    // encoded_size counts the pins itself; validate_decoded_loading caches them once.
    let fixed_logical = snapshot
        .encoded_size()?
        .checked_sub(2)
        .ok_or(Error::InvalidInput)?;
    let mut values = SharedMap::sorted_builder();
    for _ in 0..count {
        let key_len = usize::try_from(cursor.u32()?).map_err(|_| Error::InvalidInput)?;
        let value_len = usize::try_from(cursor.u32()?).map_err(|_| Error::InvalidInput)?;
        let key = cursor.take(key_len)?;
        let value = cursor.take(value_len)?;
        values.push(key, value).map_err(|_| Error::InvalidInput)?;
        if !values.fits(fixed_logical, MAX_SNAPSHOT) {
            return Err(Error::InvalidInput);
        }
    }
    if cursor.position != input.len() {
        return Err(Error::InvalidInput);
    }
    snapshot.kv = values.finish();
    Ok(snapshot)
}

pub(super) fn decode(input: &[u8]) -> Result<Snapshot> {
    // decode_unvalidated already bounded fixed_logical plus every value by
    // MAX_SNAPSHOT, and validation changes no serialized field (the hints and
    // the cached pin length are serde(skip)), so the size is not checked again.
    decode_unvalidated(input)?.validate_decoded()
}
