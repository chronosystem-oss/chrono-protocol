/*
 * chrono-protocol
 * history06.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/27.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Protocol-model slice only; native streaming/platform integration is absent.
//! Archive-local legacy bytes are not original MLS routing.
//! Existing history v1 / schema04/05 code is deliberately unchanged.
use crate::{
    history::{Delivery, HistoryMessage, MessageKind, Protection, MAX_HISTORY_RECORD},
    InvalidManifest,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use zeroize::Zeroize;

pub const ARCHIVE_SCHEMA: u32 = 6;
/// The v1 common body remains bounded by MAX_HISTORY_RECORD (32KiB) and all
/// existing body limits. A bounded wrapper adds metadata without rejecting a
/// previously valid near-limit v1 record solely due to envelope overhead.
pub const MAX_HISTORY06_RECORD: usize = MAX_HISTORY_RECORD * 2;
pub const ARCHIVE_MAGIC: &[u8; 8] = b"STHIST06";
const BINDING_DOMAIN: &[u8] = b"SafeTap/archive-local-legacy-file/v1\0";

/// Product policy must be fixed from actual legacy server limits, not guessed
/// from the unrelated MLS media envelope. No implicit production default.
#[derive(Clone, Copy)]
pub struct LegacyLimits {
    pub original_bytes: u64,
    pub preview_bytes: u64,
}
impl LegacyLimits {
    fn validate(self) -> Result<(), InvalidManifest> {
        if self.original_bytes == 0 || self.preview_bytes == 0 {
            return Err(InvalidManifest);
        }
        Ok(())
    }
}
#[derive(Clone, Copy, PartialEq, Eq, prost::Enumeration, Serialize, Deserialize)]
#[repr(i32)]
pub enum LegacyRole {
    Original = 4,
    Preview = 5,
}
#[derive(Clone, Copy, PartialEq, Eq, prost::Enumeration, Serialize, Deserialize)]
#[repr(i32)]
pub enum LegacyMissingReason {
    NotCached = 1,
    Expired = 2,
    Quota = 3,
}
#[derive(Clone, Copy, PartialEq, Eq, prost::Enumeration, Serialize, Deserialize)]
#[repr(i32)]
pub enum LegacyAttachmentOrigin {
    ServerHistory = 1,
    OrphanPending = 2,
}

/// Positive claim about bytes actually read during this export. Not a remote
/// cipher digest, remote blob ID, transport credential, or content key.
#[derive(Clone, PartialEq, Message, Serialize)]
#[prost(skip_debug)]
pub struct LegacyIncluded {
    #[prost(bytes = "vec", tag = "1")]
    pub local_reference: Vec<u8>,
    #[prost(uint64, tag = "2")]
    pub measured_length: u64,
    #[prost(bytes = "vec", tag = "3")]
    pub measured_sha256: Vec<u8>,
}
#[derive(Clone, PartialEq, Message, Serialize)]
#[prost(skip_debug)]
pub struct LegacyMissing {
    #[prost(enumeration = "LegacyMissingReason", tag = "1")]
    pub reason: i32,
}
/// Exactly one of included/missing must exist. Separate messages avoid an
/// optional fake key/digest on a missing representation. Canonical decode also
/// rejects duplicate wire fields instead of accepting last-value-wins aliases.
#[derive(Clone, PartialEq, Message, Serialize)]
#[prost(skip_debug)]
pub struct LegacyRepresentation {
    #[prost(enumeration = "LegacyRole", tag = "1")]
    pub role: i32,
    #[prost(message, optional, tag = "2")]
    pub included: Option<LegacyIncluded>,
    #[prost(message, optional, tag = "3")]
    pub missing: Option<LegacyMissing>,
}
#[derive(Clone, PartialEq, Message, Serialize)]
#[prost(skip_debug)]
pub struct LegacyAttachment {
    #[prost(string, tag = "1")]
    pub original_attachment_id: String,
    #[prost(string, tag = "2")]
    pub file_name: String,
    #[prost(string, tag = "3")]
    pub mime_type: String,
    #[prost(uint64, optional, tag = "4")]
    pub declared_length: Option<u64>,
    /// Only if supplied by the historical record, never synthesized.
    #[prost(bytes = "vec", optional, tag = "5")]
    pub historical_sha256: Option<Vec<u8>>,
    #[prost(uint32, tag = "6")]
    pub width: u32,
    #[prost(uint32, tag = "7")]
    pub height: u32,
    #[prost(message, optional, tag = "8")]
    pub original: Option<LegacyRepresentation>,
    /// None means no historical preview representation, not a cache miss.
    #[prost(message, optional, tag = "9")]
    pub preview: Option<LegacyRepresentation>,
}
/// Additive schema06 envelope: retain the *exact canonical existing v1 bytes*
/// rather than extending HistoryMessage and changing all existing codec users.
/// No legacy fields are smuggled into media_binding_context/e2ee_logical_id.
#[derive(Clone, PartialEq, Message, Serialize)]
#[prost(skip_debug)]
pub struct History06Message {
    #[prost(uint32, tag = "1")]
    pub schema_version: u32,
    #[prost(bytes = "vec", tag = "2")]
    pub common_history_v1: Vec<u8>,
    #[prost(bytes = "vec", tag = "3")]
    pub archive_local_id: Vec<u8>,
    #[prost(message, repeated, tag = "4")]
    pub legacy_attachments: Vec<LegacyAttachment>,
    /// Zero iff no legacy descriptors/gaps. Does not replace common delivery.
    #[prost(enumeration = "LegacyAttachmentOrigin", tag = "5")]
    pub legacy_origin: i32,
    /// Count known from expectedAttachmentCount but no attachment metadata
    /// exists. Never fabricate attachment IDs or turn unknown slots into files.
    #[prost(uint32, tag = "6")]
    pub unresolved_attachment_count: u32,
}

fn opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value != "."
        && value != ".."
        && !value
            .chars()
            .any(|c| c.is_control() || c == '/' || c == '\\')
}
fn file_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 255
        && value != "."
        && value != ".."
        && !value
            .chars()
            .any(|c| c.is_control() || c == '/' || c == '\\')
}
fn mime(value: &str) -> bool {
    value.len() <= 127
        && value.split_once('/').is_some_and(|(kind, subtype)| {
            !kind.is_empty() && !subtype.is_empty() && !subtype.contains('/')
        })
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/!#$&^_.+-".contains(&b))
}
fn local_id(value: &[u8]) -> bool {
    value.len() == 16 && value.iter().any(|b| *b != 0)
}
// A wire-length cap alone is insufficient: thousands of zero-byte repeated
// messages can amplify allocation before prost's post-decode validation. Walk
// borrowed top-level fields and the v1 repeated boundaries before allocating.
#[derive(Clone, Copy)]
enum WireValue<'a> {
    Scalar(u64),
    Bytes(&'a [u8]),
}
fn read_varint(bytes: &[u8], offset: &mut usize) -> Result<u64, InvalidManifest> {
    let mut result = 0u64;
    for index in 0..10 {
        let byte = *bytes.get(*offset).ok_or(InvalidManifest)?;
        *offset = offset.checked_add(1).ok_or(InvalidManifest)?;
        if index == 9 && byte > 1 {
            return Err(InvalidManifest);
        }
        result |= u64::from(byte & 0x7f) << (index * 7);
        if byte & 0x80 == 0 {
            if index != 0 && byte == 0 {
                return Err(InvalidManifest);
            }
            return Ok(result);
        }
    }
    Err(InvalidManifest)
}
fn visit_wire<'a>(
    bytes: &'a [u8],
    mut visit: impl FnMut(u32, WireValue<'a>) -> Result<(), InvalidManifest>,
) -> Result<(), InvalidManifest> {
    let mut offset = 0usize;
    while offset < bytes.len() {
        let key = read_varint(bytes, &mut offset)?;
        let field = u32::try_from(key >> 3).map_err(|_| InvalidManifest)?;
        if field == 0 || field > 0x1fff_ffff {
            return Err(InvalidManifest);
        }
        let value = match key & 7 {
            0 => WireValue::Scalar(read_varint(bytes, &mut offset)?),
            2 => {
                let length = usize::try_from(read_varint(bytes, &mut offset)?)
                    .map_err(|_| InvalidManifest)?;
                let end = offset.checked_add(length).ok_or(InvalidManifest)?;
                let value = bytes.get(offset..end).ok_or(InvalidManifest)?;
                offset = end;
                WireValue::Bytes(value)
            }
            _ => return Err(InvalidManifest),
        };
        visit(field, value)?;
    }
    Ok(())
}
pub(crate) fn preflight_common(bytes: &[u8]) -> Result<(), InvalidManifest> {
    if bytes.len() > MAX_HISTORY_RECORD {
        return Err(InvalidManifest);
    }
    let mut last = 0u32;
    let (mut attachments, mut drafts, mut reactions) = (0usize, 0usize, 0usize);
    visit_wire(bytes, |field, value| {
        if field < last || (field == last && ![17, 18, 21].contains(&field)) {
            return Err(InvalidManifest);
        }
        last = field;
        match (field, value) {
            (1 | 4 | 8 | 9 | 13 | 14 | 15 | 16 | 19, WireValue::Scalar(_)) => {}
            (17, WireValue::Bytes(_)) => attachments += 1,
            (18, WireValue::Bytes(_)) => reactions += 1,
            (21, WireValue::Bytes(_)) => drafts += 1,
            (2 | 3 | 5 | 6 | 7 | 10 | 11 | 12 | 20 | 22, WireValue::Bytes(_)) => {}
            _ => return Err(InvalidManifest),
        }
        if attachments + drafts > 6 || reactions > 64 {
            return Err(InvalidManifest);
        }
        Ok(())
    })
}
fn preflight_envelope(bytes: &[u8]) -> Result<(), InvalidManifest> {
    let mut last = 0u32;
    let mut legacy = 0usize;
    visit_wire(bytes, |field, value| {
        if field < last || (field == last && field != 4) {
            return Err(InvalidManifest);
        }
        last = field;
        match (field, value) {
            (1, WireValue::Scalar(value)) if value == u64::from(ARCHIVE_SCHEMA) => {}
            (2, WireValue::Bytes(common)) => preflight_common(common)?,
            (3, WireValue::Bytes(archive)) if local_id(archive) => {}
            (4, WireValue::Bytes(_)) => {
                legacy += 1;
                if legacy > 6 {
                    return Err(InvalidManifest);
                }
            }
            (5, WireValue::Scalar(value))
                if value <= LegacyAttachmentOrigin::OrphanPending as u64 => {}
            (6, WireValue::Scalar(value)) if value <= 6 => {}
            _ => return Err(InvalidManifest),
        }
        Ok(())
    })
}
impl LegacyRepresentation {
    fn validate(&self, role: LegacyRole, maximum: u64) -> Result<(), InvalidManifest> {
        if self.role != role as i32 {
            return Err(InvalidManifest);
        }
        match (&self.included, &self.missing) {
            (Some(v), None)
                if local_id(&v.local_reference)
                    && v.measured_length <= maximum
                    && v.measured_sha256.len() == 32 =>
            {
                Ok(())
            }
            (None, Some(v)) if LegacyMissingReason::try_from(v.reason).is_ok() => Ok(()),
            _ => Err(InvalidManifest),
        }
    }
}
impl History06Message {
    /// Called only after native header/schema dispatch. Does not verify file
    /// contents: the archive streaming parser must hash/length-check each file.
    pub fn validate(&self, limits: LegacyLimits) -> Result<HistoryMessage, InvalidManifest> {
        limits.validate()?;
        if self.schema_version != ARCHIVE_SCHEMA
            || self.legacy_attachments.len() > 6
            || self.unresolved_attachment_count > 6
            || self.common_history_v1.len() > MAX_HISTORY_RECORD
            || !local_id(&self.archive_local_id)
            || self.encoded_len() > MAX_HISTORY06_RECORD
        {
            return Err(InvalidManifest);
        }
        // Canonical v1 decode performs the bounded preflight before allocation.
        let common = HistoryMessage::decode_canonical(&self.common_history_v1)?;
        let count = common.attachments.len()
            + common.draft_attachments.len()
            + self.legacy_attachments.len();
        let unresolved =
            usize::try_from(self.unresolved_attachment_count).map_err(|_| InvalidManifest)?;
        let total = count.checked_add(unresolved).ok_or(InvalidManifest)?;
        if total > 6
            || common
                .expected_attachment_count
                .is_some_and(|v| v < total as u32)
        {
            return Err(InvalidManifest);
        }
        let has_legacy = !self.legacy_attachments.is_empty() || unresolved != 0;
        if has_legacy {
            let origin = LegacyAttachmentOrigin::try_from(self.legacy_origin)
                .map_err(|_| InvalidManifest)?;
            let compatible = match origin {
                LegacyAttachmentOrigin::ServerHistory => {
                    common.protection == Protection::LegacyServer as i32
                        && common.delivery == Delivery::Sent as i32
                }
                LegacyAttachmentOrigin::OrphanPending => {
                    common.protection == Protection::ClientE2ee as i32
                        && [Delivery::DraftPending as i32, Delivery::DraftFailed as i32]
                            .contains(&common.delivery)
                }
            };
            if !compatible
                || common.message_kind != MessageKind::Text as i32
                || !common.attachments.is_empty()
                || !common.draft_attachments.is_empty()
                || common.e2ee_logical_id.is_some()
                || common.media_binding_context.is_some()
                || common.deleted_at_utc_micros.is_some()
                || common
                    .expected_attachment_count
                    .is_some_and(|v| v != total as u32)
                || (unresolved != 0 && common.expected_attachment_count.is_none())
            {
                return Err(InvalidManifest);
            }
        } else if self.legacy_origin != 0 || unresolved != 0 {
            return Err(InvalidManifest);
        }
        let mut attachment_ids = HashSet::new();
        let mut references = HashSet::new();
        for a in &self.legacy_attachments {
            if !opaque_id(&a.original_attachment_id)
                || !attachment_ids.insert(&a.original_attachment_id)
                || !file_name(&a.file_name)
                || !mime(&a.mime_type)
                || a.historical_sha256.as_ref().is_some_and(|v| v.len() != 32)
                || a.width > 32768
                || a.height > 32768
                || (a.width == 0) != (a.height == 0)
            {
                return Err(InvalidManifest);
            }
            let original = a.original.as_ref().ok_or(InvalidManifest)?;
            original.validate(LegacyRole::Original, limits.original_bytes)?;
            if let Some(p) = &a.preview {
                p.validate(LegacyRole::Preview, limits.preview_bytes)?;
            }
            if let Some(bytes) = &original.included {
                if a.declared_length
                    .is_some_and(|n| n != bytes.measured_length)
                    || a.historical_sha256
                        .as_ref()
                        .is_some_and(|sha| sha != &bytes.measured_sha256)
                {
                    return Err(InvalidManifest);
                }
            }
            for representation in [Some(original), a.preview.as_ref()].into_iter().flatten() {
                if let Some(bytes) = &representation.included {
                    if !references.insert(&bytes.local_reference) {
                        return Err(InvalidManifest);
                    }
                }
            }
        }
        Ok(common)
    }
    pub fn validate_for_owner(
        &self,
        owner: &str,
        limits: LegacyLimits,
    ) -> Result<HistoryMessage, InvalidManifest> {
        let common = self.validate(limits)?;
        common.validate_for_owner(owner)?;
        Ok(common)
    }
    /// Sole supported untrusted-input entry point. Raw prost Message::decode
    /// bypasses pre-allocation checks and must not be used by FFI/platform code.
    /// These private models intentionally do not implement JSON Deserialize.
    pub fn decode_canonical(bytes: &[u8], limits: LegacyLimits) -> Result<Self, InvalidManifest> {
        if bytes.len() > MAX_HISTORY06_RECORD {
            return Err(InvalidManifest);
        }
        preflight_envelope(bytes)?;
        let value = Self::decode(bytes).map_err(|_| InvalidManifest)?;
        value.validate(limits)?;
        let canonical = zeroize::Zeroizing::new(value.encode_to_vec());
        if canonical.as_slice() != bytes {
            return Err(InvalidManifest);
        }
        Ok(value)
    }
    /// Reference is metadata, never a filesystem path. Canonical domain-bound
    /// bytes go inside the outer authenticated archive; not an MLS AAD alias.
    pub fn binding_for(
        &self,
        attachment_index: usize,
        role: LegacyRole,
        limits: LegacyLimits,
    ) -> Result<ArchiveLocalBinding, InvalidManifest> {
        let common = self.validate(limits)?;
        let a = self
            .legacy_attachments
            .get(attachment_index)
            .ok_or(InvalidManifest)?;
        let representation = match role {
            LegacyRole::Original => a.original.as_ref(),
            LegacyRole::Preview => a.preview.as_ref(),
        }
        .ok_or(InvalidManifest)?;
        let included = representation.included.as_ref().ok_or(InvalidManifest)?;
        let mut encoded = BINDING_DOMAIN.to_vec();
        encoded.extend_from_slice(&ARCHIVE_SCHEMA.to_be_bytes());
        for field in [
            &self.archive_local_id[..],
            common.thread_id.as_bytes(),
            common.message_id.as_bytes(),
            a.original_attachment_id.as_bytes(),
            &included.local_reference[..],
        ] {
            let length = u16::try_from(field.len()).map_err(|_| InvalidManifest)?;
            encoded.extend_from_slice(&length.to_be_bytes());
            encoded.extend_from_slice(field);
        }
        encoded.push(role as u8);
        encoded.push(u8::try_from(self.legacy_origin).map_err(|_| InvalidManifest)?);
        encoded.extend_from_slice(&included.measured_length.to_be_bytes());
        encoded.extend_from_slice(&included.measured_sha256);
        Ok(ArchiveLocalBinding(encoded))
    }
}
/// No Debug/Display/AsRef<Path>. Callers may borrow only authenticated metadata.
pub struct ArchiveLocalBinding(Vec<u8>);
impl ArchiveLocalBinding {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}
impl Drop for ArchiveLocalBinding {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
impl Drop for History06Message {
    fn drop(&mut self) {
        self.common_history_v1.zeroize();
        self.archive_local_id.zeroize();
    }
}
impl Drop for LegacyAttachment {
    fn drop(&mut self) {
        self.original_attachment_id.zeroize();
        self.file_name.zeroize();
        self.mime_type.zeroize();
        if let Some(v) = &mut self.historical_sha256 {
            v.zeroize();
        }
    }
}
impl Drop for LegacyIncluded {
    fn drop(&mut self) {
        self.local_reference.zeroize();
        self.measured_sha256.zeroize();
    }
}
