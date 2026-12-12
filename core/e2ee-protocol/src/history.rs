/*
 * chrono-protocol
 * history.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Portable private history, distinct from live MLS state and retry operations.
use crate::{validate_attachments, AttachmentManifest, InvalidManifest};
use prost::Message;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
pub const MAX_HISTORY_RECORD: usize = 32 * 1024;
#[derive(Clone, Copy, PartialEq, Eq, prost::Enumeration)]
#[repr(i32)]
pub enum MessageKind {
    Text = 1,
    ServerCallLog = 2,
}
#[derive(Clone, Copy, PartialEq, Eq, prost::Enumeration)]
#[repr(i32)]
pub enum Protection {
    ClientE2ee = 1,
    ServerCallLog = 2,
    LegacyServer = 3,
}
#[derive(Clone, Copy, PartialEq, Eq, prost::Enumeration)]
#[repr(i32)]
pub enum SenderState {
    Known = 1,
    Unknown = 2,
}
#[derive(Clone, Copy, PartialEq, Eq, prost::Enumeration)]
#[repr(i32)]
pub enum Delivery {
    Sent = 1,
    DraftPending = 2,
    DraftFailed = 3,
}
#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[prost(skip_debug)]
pub struct ReplyPreview {
    #[prost(string, tag = "1")]
    pub message_id: String,
    #[prost(enumeration = "SenderState", tag = "2")]
    pub sender_state: i32,
    #[prost(string, optional, tag = "3")]
    pub sender_user_id: Option<String>,
    #[prost(string, optional, tag = "4")]
    pub body: Option<String>,
    #[prost(sint64, optional, tag = "5")]
    pub deleted_at_utc_micros: Option<i64>,
    #[prost(uint32, tag = "6")]
    pub attachment_count: u32,
    #[prost(bool, optional, tag = "7")]
    pub sender_deleted: Option<bool>,
}
#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[prost(skip_debug)]
pub struct Reaction {
    #[prost(string, tag = "1")]
    pub emoji: String,
    #[prost(uint32, tag = "2")]
    pub count: u32,
    #[prost(bool, tag = "3")]
    pub reacted_by_owner: bool,
}
/// Local-only draft representation. No fabricated remote blob, key or acceptance.
#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[prost(skip_debug)]
pub struct DraftAttachment {
    #[prost(string, tag = "1")]
    pub local_attachment_id: String,
    #[prost(string, tag = "2")]
    pub file_name: String,
    #[prost(string, tag = "3")]
    pub mime_type: String,
    #[prost(uint64, tag = "4")]
    pub plaintext_length: u64,
    #[prost(uint32, tag = "5")]
    pub width: u32,
    #[prost(uint32, tag = "6")]
    pub height: u32,
}
#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[prost(skip_debug)]
pub struct HistoryMessage {
    #[prost(uint32, tag = "1")]
    pub version: u32,
    #[prost(string, tag = "2")]
    pub thread_id: String,
    #[prost(string, tag = "3")]
    pub message_id: String,
    #[prost(enumeration = "SenderState", tag = "4")]
    pub sender_state: i32,
    #[prost(string, optional, tag = "5")]
    pub sender_user_id: Option<String>,
    #[prost(string, optional, tag = "6")]
    pub client_message_id: Option<String>,
    #[prost(string, optional, tag = "7")]
    pub body: Option<String>,
    #[prost(enumeration = "MessageKind", tag = "8")]
    pub message_kind: i32,
    #[prost(enumeration = "Protection", tag = "9")]
    pub protection: i32,
    #[prost(string, optional, tag = "10")]
    pub reply_to_message_id: Option<String>,
    #[prost(string, optional, tag = "11")]
    pub forward_from_message_id: Option<String>,
    #[prost(message, optional, tag = "12")]
    pub reply_preview: Option<ReplyPreview>,
    #[prost(sint64, optional, tag = "13")]
    pub created_at_utc_micros: Option<i64>,
    #[prost(sint64, optional, tag = "14")]
    pub edited_at_utc_micros: Option<i64>,
    #[prost(sint64, optional, tag = "15")]
    pub deleted_at_utc_micros: Option<i64>,
    #[prost(uint32, optional, tag = "16")]
    pub expected_attachment_count: Option<u32>,
    #[prost(message, repeated, tag = "17")]
    pub attachments: Vec<AttachmentManifest>,
    #[prost(message, repeated, tag = "18")]
    pub reactions: Vec<Reaction>,
    #[prost(enumeration = "Delivery", tag = "19")]
    pub delivery: i32,
    #[prost(bytes = "vec", optional, tag = "20")]
    pub e2ee_logical_id: Option<Vec<u8>>,
    #[prost(message, repeated, tag = "21")]
    pub draft_attachments: Vec<DraftAttachment>,
    /// env1 + original sender account16 + thread16 + logical16, taken from verified routing.
    #[prost(bytes = "vec", optional, tag = "22")]
    pub media_binding_context: Option<Vec<u8>>,
}
fn id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
}
fn sender(state: i32, value: &Option<String>) -> bool {
    match SenderState::try_from(state) {
        Ok(SenderState::Known) => value.as_deref().is_some_and(id),
        Ok(SenderState::Unknown) => value.as_deref().is_none_or(id),
        _ => false,
    }
}
fn text(value: &Option<String>) -> bool {
    value.as_ref().is_none_or(|v| v.len() <= 8192)
}
impl HistoryMessage {
    pub fn validate(&self) -> Result<(), InvalidManifest> {
        let kind = MessageKind::try_from(self.message_kind).map_err(|_| InvalidManifest)?;
        let protection = Protection::try_from(self.protection).map_err(|_| InvalidManifest)?;
        let delivery = Delivery::try_from(self.delivery).map_err(|_| InvalidManifest)?;
        let count = self.attachments.len() + self.draft_attachments.len();
        if self.version != 1
            || !id(&self.thread_id)
            || !id(&self.message_id)
            || !sender(self.sender_state, &self.sender_user_id)
            || !text(&self.body)
            || [
                &self.client_message_id,
                &self.reply_to_message_id,
                &self.forward_from_message_id,
            ]
            .into_iter()
            .any(|v| v.as_deref().is_some_and(|s| !id(s)))
            || count > 6
            || self
                .expected_attachment_count
                .is_some_and(|v| v > 6 || v < (count as u32))
            || (kind == MessageKind::ServerCallLog) != (protection == Protection::ServerCallLog)
            || (kind == MessageKind::ServerCallLog && delivery != Delivery::Sent)
            || (delivery == Delivery::Sent && !self.draft_attachments.is_empty())
            || self.reactions.len() > 64
            || self
                .e2ee_logical_id
                .as_ref()
                .is_some_and(|v| v.len() != 16 || v.iter().all(|b| *b == 0))
            || (protection == Protection::ClientE2ee
                && delivery == Delivery::Sent
                && self.e2ee_logical_id.is_none())
            || self.encoded_len() > MAX_HISTORY_RECORD
        {
            return Err(InvalidManifest);
        }
        if let Some(context) = &self.media_binding_context {
            // Exactly 49 bytes: environment(1) then three 16-byte IDs (owner, thread, logical).
            let context_ok = match <&[u8; 49]>::try_from(context.as_slice()) {
                Ok([environment, ids @ ..]) => {
                    let (ids, _) = ids.as_chunks::<16>();
                    (1..=3).contains(environment)
                        && !ids.iter().any(|id| id.iter().all(|b| *b == 0))
                        && self.e2ee_logical_id.as_ref().is_some_and(|logical| {
                            ids.get(2)
                                .is_some_and(|last| logical.as_slice() == last.as_slice())
                        })
                }
                Err(_) => false,
            };
            if !context_ok {
                return Err(InvalidManifest);
            }
        }
        if !self.attachments.is_empty() && self.media_binding_context.is_none() {
            return Err(InvalidManifest);
        }
        validate_attachments(&self.attachments)?;
        if let Some(p) = &self.reply_preview {
            if !id(&p.message_id)
                || !sender(p.sender_state, &p.sender_user_id)
                || !text(&p.body)
                || p.attachment_count > 6
            {
                return Err(InvalidManifest);
            }
        }
        let mut emoji = std::collections::HashSet::new();
        for r in &self.reactions {
            if r.emoji.is_empty()
                || r.emoji.len() > 64
                || r.emoji.chars().any(char::is_control)
                || r.count == 0
                || r.count > i32::MAX as u32
                || !emoji.insert(&r.emoji)
            {
                return Err(InvalidManifest);
            }
        }
        let mut drafts = std::collections::HashSet::new();
        for a in &self.draft_attachments {
            if !id(&a.local_attachment_id)
                || !drafts.insert(&a.local_attachment_id)
                || a.file_name.is_empty()
                || a.file_name.len() > 255
                || a.file_name == "."
                || a.file_name == ".."
                || a.file_name
                    .chars()
                    .any(|c| c.is_control() || c == '/' || c == '\\')
                || a.mime_type.len() > 127
                || !a.mime_type.contains('/')
                || !a
                    .mime_type
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"/!#$&^_.+-".contains(&b))
                || a.plaintext_length > 10 * 1024 * 1024
                || a.width > 32768
                || a.height > 32768
                || (a.width == 0) != (a.height == 0)
            {
                return Err(InvalidManifest);
            }
        }
        Ok(())
    }
    pub fn is_own(&self, verified_owner: &str) -> bool {
        self.sender_state == SenderState::Known as i32
            && self.sender_user_id.as_deref() == Some(verified_owner)
    }
    pub fn validate_for_owner(&self, verified_owner: &str) -> Result<(), InvalidManifest> {
        self.validate()?;
        if !id(verified_owner)
            || (self.delivery != Delivery::Sent as i32 && !self.is_own(verified_owner))
        {
            return Err(InvalidManifest);
        }
        Ok(())
    }
    pub fn decode_canonical(bytes: &[u8]) -> Result<Self, InvalidManifest> {
        crate::history06::preflight_common(bytes)?;
        let value = Self::decode(bytes).map_err(|_| InvalidManifest)?;
        value.validate()?;
        let canonical = zeroize::Zeroizing::new(value.encode_to_vec());
        if canonical.as_slice() != bytes {
            return Err(InvalidManifest);
        }
        Ok(value)
    }
}
impl Drop for HistoryMessage {
    fn drop(&mut self) {
        self.body.zeroize();
        self.thread_id.zeroize();
        self.message_id.zeroize();
        self.sender_user_id.zeroize();
        self.client_message_id.zeroize();
        self.reply_to_message_id.zeroize();
        self.forward_from_message_id.zeroize();
    }
}
impl Drop for ReplyPreview {
    fn drop(&mut self) {
        self.body.zeroize();
        self.message_id.zeroize();
        self.sender_user_id.zeroize();
    }
}
impl Drop for Reaction {
    fn drop(&mut self) {
        self.emoji.zeroize();
    }
}
impl Drop for DraftAttachment {
    fn drop(&mut self) {
        self.local_attachment_id.zeroize();
        self.file_name.zeroize();
        self.mime_type.zeroize();
    }
}
