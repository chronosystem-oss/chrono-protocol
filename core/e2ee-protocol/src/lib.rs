/*
 * chrono-protocol
 * lib.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Shared private manifest codec; no crypto provider, HTTP, database or platform dependencies.
#![forbid(unsafe_code)]
pub mod control;
pub mod history;
pub mod history06;
pub mod history_roster;
pub mod secret_bytes;
use prost::Message;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidManifest;

/// Optional preview is its own ciphertext representation, never an extra
/// user attachment. Its key/ID must be distinct from the original.
#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[prost(skip_debug)]
#[serde(deny_unknown_fields)]
pub struct ThumbnailManifest {
    #[prost(bytes = "vec", tag = "1")]
    pub blob_id: Vec<u8>,
    #[prost(bytes = "vec", tag = "2")]
    pub representation_id: Vec<u8>,
    #[prost(bytes = "vec", tag = "3")]
    #[serde(deserialize_with = "secret_bytes::deserialize")]
    pub content_key: Vec<u8>,
    #[prost(bytes = "vec", tag = "4")]
    pub cipher_sha256: Vec<u8>,
    #[prost(uint64, tag = "5")]
    pub plaintext_length: u64,
    #[prost(uint32, tag = "6")]
    pub width: u32,
    #[prost(uint32, tag = "7")]
    pub height: u32,
    #[prost(string, tag = "8")]
    pub mime_type: String,
}
impl Drop for ThumbnailManifest {
    fn drop(&mut self) {
        self.content_key.zeroize();
        self.mime_type.zeroize();
    }
}
impl ThumbnailManifest {
    pub fn validate(&self) -> Result<(), InvalidManifest> {
        if [&self.blob_id, &self.representation_id]
            .iter()
            .any(|id| id.len() != 16 || id.iter().all(|b| *b == 0))
            || self.content_key.len() != 32
            || self.content_key.iter().all(|b| *b == 0)
            || self.cipher_sha256.len() != 32
            || self.plaintext_length == 0
            || self.plaintext_length > 1024 * 1024
            || self.width == 0
            || self.height == 0
            || self.width > 4096
            || self.height > 4096
            || !matches!(
                self.mime_type.as_str(),
                "image/jpeg" | "image/png" | "image/webp"
            )
        {
            return Err(InvalidManifest);
        }
        Ok(())
    }
}

/// Private metadata travels only inside authenticated MLS ciphertext.
#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[prost(skip_debug)]
#[serde(deny_unknown_fields)]
pub struct AttachmentManifest {
    #[prost(bytes = "vec", tag = "1")]
    pub blob_id: Vec<u8>,
    #[prost(bytes = "vec", tag = "2")]
    pub representation_id: Vec<u8>,
    #[prost(bytes = "vec", tag = "3")]
    #[serde(deserialize_with = "secret_bytes::deserialize")]
    pub content_key: Vec<u8>,
    #[prost(bytes = "vec", tag = "4")]
    pub cipher_sha256: Vec<u8>,
    #[prost(uint64, tag = "5")]
    pub plaintext_length: u64,
    #[prost(string, tag = "6")]
    pub file_name: String,
    #[prost(string, tag = "7")]
    pub mime_type: String,
    #[prost(uint32, tag = "8")]
    pub width: u32,
    #[prost(uint32, tag = "9")]
    pub height: u32,
    #[prost(uint64, tag = "10")]
    pub duration_ms: u64,
    #[prost(uint32, tag = "11")]
    pub format_version: u32,
    #[prost(message, optional, boxed, tag = "12")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<Box<ThumbnailManifest>>,
}

impl Drop for AttachmentManifest {
    fn drop(&mut self) {
        self.content_key.zeroize();
        self.file_name.zeroize();
        self.mime_type.zeroize();
    }
}

impl AttachmentManifest {
    pub fn validate(&self) -> Result<(), InvalidManifest> {
        if self.format_version != 1
            || [&self.blob_id, &self.representation_id]
                .iter()
                .any(|id| id.len() != 16 || id.iter().all(|b| *b == 0))
            || self.content_key.len() != 32
            || self.content_key.iter().all(|b| *b == 0)
            || self.cipher_sha256.len() != 32
            || self.plaintext_length == 0
            || self.plaintext_length > 10 * 1024 * 1024
            || self.file_name.is_empty()
            || self.file_name.len() > 255
            || self
                .file_name
                .chars()
                .any(|c| c.is_control() || c == '/' || c == '\\')
            || self.file_name == "."
            || self.file_name == ".."
            || self.mime_type.len() > 127
            || !self.mime_type.contains('/')
            || !self
                .mime_type
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/!#$&^_.+-".contains(&b))
            || self.width > 32768
            || self.height > 32768
            || (self.width == 0) != (self.height == 0)
            || self.duration_ms > 24 * 60 * 60 * 1000
        {
            return Err(InvalidManifest);
        }
        if let Some(thumbnail) = &self.thumbnail {
            thumbnail.validate()?;
            if thumbnail.blob_id == self.blob_id
                || thumbnail.representation_id == self.representation_id
                || thumbnail.content_key == self.content_key
            {
                return Err(InvalidManifest);
            }
        }
        Ok(())
    }
}

/// Bounded per-message set validation, shared by live messages and archives.
/// Failed pushes do not consume a slot. Keys retained for duplicate detection
/// are wiped on drop; at most twelve representation keys are retained.
#[derive(Default)]
pub struct AttachmentSetValidator {
    count: usize,
    blob_ids: std::collections::HashSet<[u8; 16]>,
    representation_ids: std::collections::HashSet<[u8; 16]>,
    keys: Vec<zeroize::Zeroizing<Vec<u8>>>,
}
impl AttachmentSetValidator {
    pub fn push(&mut self, item: &AttachmentManifest) -> Result<(), InvalidManifest> {
        item.validate()?;
        if self.count >= 6 {
            return Err(InvalidManifest);
        }
        let mut representations = vec![(&item.blob_id, &item.representation_id, &item.content_key)];
        if let Some(t) = &item.thumbnail {
            representations.push((&t.blob_id, &t.representation_id, &t.content_key));
        }
        for (blob, representation, key) in &representations {
            let blob: [u8; 16] = blob.as_slice().try_into().map_err(|_| InvalidManifest)?;
            let representation: [u8; 16] = representation
                .as_slice()
                .try_into()
                .map_err(|_| InvalidManifest)?;
            if self.blob_ids.contains(&blob)
                || self.representation_ids.contains(&representation)
                || self
                    .keys
                    .iter()
                    .any(|previous| previous.as_slice() == key.as_slice())
            {
                return Err(InvalidManifest);
            }
        }
        for (blob, representation, key) in representations {
            self.blob_ids
                .insert(blob.as_slice().try_into().map_err(|_| InvalidManifest)?);
            self.representation_ids.insert(
                representation
                    .as_slice()
                    .try_into()
                    .map_err(|_| InvalidManifest)?,
            );
            self.keys.push(zeroize::Zeroizing::new(key.clone()));
        }
        self.count += 1;
        Ok(())
    }
}

pub fn validate_attachments(items: &[AttachmentManifest]) -> Result<(), InvalidManifest> {
    let mut validator = AttachmentSetValidator::default();
    for item in items {
        validator.push(item)?;
    }
    Ok(())
}
