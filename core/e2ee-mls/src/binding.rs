/*
 * chrono-protocol
 * binding.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Versioned application framing. Cryptographic authentication remains MLS.
use crate::{Error, Result};
use prost::Message;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

pub const CREDENTIAL_SIZE: usize = 49;
pub const ENROLLMENT_DOMAIN: &[u8] = b"SafeTap-E2EE-Enrollment-v1\0";
pub const MAX_ENVELOPE: usize = 16 * 1024;

/// Public account/device binding; never contains an identity private key.
#[derive(Clone, PartialEq, Eq)]
pub struct CredentialBinding {
    pub environment: u8,
    pub account: [u8; 16],
    pub device: [u8; 16],
    pub identity_epoch: u64,
}

impl CredentialBinding {
    fn validate(&self) -> Result<()> {
        if !(1..=3).contains(&self.environment)
            || self.account == [0; 16]
            || self.device == [0; 16]
            || self.identity_epoch == 0
            || self.identity_epoch > i64::MAX as u64
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut out = b"STIDENT1".to_vec();
        out.push(self.environment);
        out.extend_from_slice(&self.account);
        out.extend_from_slice(&self.device);
        out.extend_from_slice(&self.identity_epoch.to_be_bytes());
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != CREDENTIAL_SIZE {
            return Err(Error::InvalidInput);
        }
        // The length is exactly CREDENTIAL_SIZE (8 + 1 + 16 + 16 + 8), so none of the splits below can fail.
        let (magic, rest) = bytes.split_first_chunk::<8>().ok_or(Error::InvalidInput)?;
        let (environment, rest) = rest.split_first().ok_or(Error::InvalidInput)?;
        let (account, rest) = rest.split_first_chunk::<16>().ok_or(Error::InvalidInput)?;
        let (device, rest) = rest.split_first_chunk::<16>().ok_or(Error::InvalidInput)?;
        let (identity_epoch, _) = rest.split_first_chunk::<8>().ok_or(Error::InvalidInput)?;
        if magic != b"STIDENT1" {
            return Err(Error::InvalidInput);
        }
        let value = Self {
            environment: *environment,
            account: *account,
            device: *device,
            identity_epoch: u64::from_be_bytes(*identity_epoch),
        };
        value.validate()?;
        Ok(value)
    }
}

/// Exact v1 routing authenticated both as MLS AAD and inside PrivateMessage.
/// IDs are UUID raw bytes, not platform-local string representations.
#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoutingBinding {
    #[prost(uint32, tag = "1")]
    pub version: u32,
    #[prost(uint32, tag = "2")]
    pub environment: u32,
    #[prost(bytes = "vec", tag = "3")]
    pub thread_id: Vec<u8>,
    #[prost(bytes = "vec", tag = "4")]
    pub group_id: Vec<u8>,
    #[prost(uint64, tag = "5")]
    pub group_generation: u64,
    #[prost(uint64, tag = "6")]
    pub mls_epoch: u64,
    #[prost(bytes = "vec", tag = "7")]
    pub sender_credential: Vec<u8>,
    #[prost(bytes = "vec", tag = "8")]
    pub recipient_credential: Vec<u8>,
    #[prost(bytes = "vec", tag = "9")]
    pub logical_id: Vec<u8>,
    #[prost(bytes = "vec", tag = "10")]
    pub attempt_id: Vec<u8>,
    #[prost(bytes = "vec", repeated, tag = "11")]
    #[serde(default)]
    pub blob_ids: Vec<Vec<u8>>,
    #[prost(uint32, tag = "12")]
    #[serde(default)]
    pub delivery_class: u32,
}

impl RoutingBinding {
    pub fn validate(&self) -> Result<()> {
        let sender = CredentialBinding::decode(&self.sender_credential)?;
        let recipient = CredentialBinding::decode(&self.recipient_credential)?;
        if self.version != 1
            || self.delivery_class > 1
            || self.environment != u32::from(sender.environment)
            || sender.environment != recipient.environment
            || sender.account == recipient.account
            || sender.device == recipient.device
            || self.group_generation == 0
            || self.mls_epoch == 0
            || self.mls_epoch > i64::MAX as u64
            || self.group_generation > i64::MAX as u64
            || [
                &self.thread_id,
                &self.group_id,
                &self.logical_id,
                &self.attempt_id,
            ]
            .iter()
            .any(|id| id.len() != 16 || id.iter().all(|byte| *byte == 0))
        {
            return Err(Error::InvalidInput);
        }
        if self.blob_ids.len() > 12
            || self
                .blob_ids
                .iter()
                .any(|id| id.len() != 16 || id.iter().all(|b| *b == 0))
            || self
                .blob_ids
                .windows(2)
                .any(|ids| matches!(ids, [a, b] if a >= b))
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }

    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        self.validate()?;
        Ok(self.encode_to_vec())
    }
}

/// Operation-local proof of complete routing validation and exact canonical
/// bytes. Its immutable borrow prevents changing the routing after validation;
/// private fields prevent constructing an unchecked token outside this module.
pub(crate) struct ValidatedRouting<'a> {
    binding: &'a RoutingBinding,
    canonical: Vec<u8>,
}

impl<'a> ValidatedRouting<'a> {
    pub(crate) fn new(binding: &'a RoutingBinding) -> Result<Self> {
        binding.validate()?;
        Ok(Self {
            binding,
            canonical: binding.encode_to_vec(),
        })
    }

    pub(crate) fn canonical(&self) -> &[u8] {
        &self.canonical
    }
    pub(crate) fn binding(&self) -> &'a RoutingBinding {
        self.binding
    }
}

pub use chrono_protocol_codec::control::MessageControl;
pub use chrono_protocol_codec::secret_bytes;
pub use chrono_protocol_codec::{AttachmentManifest, ThumbnailManifest};

#[derive(Clone, PartialEq, Message)]
#[prost(skip_debug)]
struct ApplicationEnvelope {
    #[prost(uint32, tag = "1")]
    version: u32,
    #[prost(bytes = "vec", tag = "2")]
    binding: Vec<u8>,
    #[prost(bytes = "vec", tag = "3")]
    body: Vec<u8>,
    #[prost(message, repeated, tag = "4")]
    attachments: Vec<AttachmentManifest>,
    #[prost(message, optional, tag = "5")]
    control: Option<MessageControl>,
    /// Sender report tag (report_tag.rs); absent in messages from earlier versions.
    #[prost(message, optional, tag = "6")]
    report: Option<ReportTag>,
}

/// The sender's report tag: the nonce of the body commitment and the identity signature.
#[derive(Clone, PartialEq, Message)]
pub struct ReportTag {
    #[prost(bytes = "vec", tag = "1")]
    pub nonce: Vec<u8>,
    #[prost(bytes = "vec", tag = "2")]
    pub signature: Vec<u8>,
}

impl Drop for ApplicationEnvelope {
    fn drop(&mut self) {
        self.body.zeroize();
    }
}

pub struct ApplicationContent {
    pub body: Vec<u8>,
    pub attachments: Vec<AttachmentManifest>,
    pub control: Option<MessageControl>,
    pub report: Option<ReportTag>,
}

fn validate_application(
    routing: &ValidatedRouting<'_>,
    body: &[u8],
    attachments: &[AttachmentManifest],
    control: Option<&MessageControl>,
) -> Result<()> {
    let binding = routing.binding();
    if let Some(control) = control {
        control.validate().map_err(|_| Error::InvalidInput)?;
        if control.delivery_class() != binding.delivery_class
            || control.target_logical_id == binding.logical_id
        {
            return Err(Error::InvalidInput);
        }
        match control.kind {
            1 => validate_content(body, attachments)?,
            2 => {
                if !attachments.is_empty() {
                    return Err(Error::InvalidInput);
                }
                validate_content(body, attachments)?;
            }
            3..=5 => {
                if !body.is_empty() || !attachments.is_empty() {
                    return Err(Error::InvalidInput);
                }
            }
            _ => return Err(Error::InvalidInput),
        }
    } else {
        if binding.delivery_class != 0 {
            return Err(Error::InvalidInput);
        }
        validate_content(body, attachments)?;
    }
    validate_blob_references(binding, attachments)
}

fn validate_content(body: &[u8], attachments: &[AttachmentManifest]) -> Result<()> {
    let text = std::str::from_utf8(body).map_err(|_| Error::InvalidInput)?;
    if body.len() > 8000
        || text.chars().count() > 2000
        || (text.trim().is_empty() && attachments.is_empty())
        || attachments.len() > 6
    {
        return Err(Error::InvalidInput);
    }
    chrono_protocol_codec::validate_attachments(attachments).map_err(|_| Error::InvalidInput)?;
    Ok(())
}

fn validate_blob_references(
    binding: &RoutingBinding,
    attachments: &[AttachmentManifest],
) -> Result<()> {
    let mut expected = Vec::new();
    for item in attachments {
        expected.push(item.blob_id.clone());
        if let Some(preview) = &item.thumbnail {
            expected.push(preview.blob_id.clone());
        }
    }
    expected.sort();
    if expected != binding.blob_ids {
        return Err(Error::CryptoRejected);
    }
    Ok(())
}

pub fn encode_application(binding: &RoutingBinding, body: &[u8]) -> Result<Vec<u8>> {
    encode_application_validated(&ValidatedRouting::new(binding)?, body)
}

pub(crate) fn encode_application_validated(
    routing: &ValidatedRouting<'_>,
    body: &[u8],
) -> Result<Vec<u8>> {
    encode_application_content_validated(routing, body, &[])
}

pub fn encode_application_content(
    binding: &RoutingBinding,
    body: &[u8],
    attachments: &[AttachmentManifest],
) -> Result<Vec<u8>> {
    encode_application_content_validated(&ValidatedRouting::new(binding)?, body, attachments)
}

pub(crate) fn encode_application_content_validated(
    routing: &ValidatedRouting<'_>,
    body: &[u8],
    attachments: &[AttachmentManifest],
) -> Result<Vec<u8>> {
    encode_application_event_validated(routing, body, attachments, None)
}

pub fn encode_application_event(
    binding: &RoutingBinding,
    body: &[u8],
    attachments: &[AttachmentManifest],
    control: Option<&MessageControl>,
) -> Result<Vec<u8>> {
    encode_application_event_validated(&ValidatedRouting::new(binding)?, body, attachments, control)
}

pub(crate) fn encode_application_event_validated(
    routing: &ValidatedRouting<'_>,
    body: &[u8],
    attachments: &[AttachmentManifest],
    control: Option<&MessageControl>,
) -> Result<Vec<u8>> {
    encode_application_tagged_validated(routing, body, attachments, control, None)
}

/// As [encode_application_event_validated], with the sender's report tag (plain text only).
pub(crate) fn encode_application_tagged_validated(
    routing: &ValidatedRouting<'_>,
    body: &[u8],
    attachments: &[AttachmentManifest],
    control: Option<&MessageControl>,
    report: Option<ReportTag>,
) -> Result<Vec<u8>> {
    validate_application(routing, body, attachments, control)?;
    if report.is_some() && (!attachments.is_empty() || control.is_some()) {
        return Err(Error::InvalidInput);
    }
    let envelope = ApplicationEnvelope {
        version: 1,
        binding: routing.canonical().to_vec(),
        body: body.to_vec(),
        attachments: attachments.to_vec(),
        control: control.cloned(),
        report,
    };
    let out = envelope.encode_to_vec();
    if out.len() > MAX_ENVELOPE {
        return Err(Error::InvalidInput);
    }
    Ok(out)
}

pub fn decode_application_content(
    bytes: &[u8],
    expected: &RoutingBinding,
) -> Result<ApplicationContent> {
    decode_application_content_validated(bytes, &ValidatedRouting::new(expected)?)
}

pub(crate) fn decode_application_content_validated(
    bytes: &[u8],
    expected: &ValidatedRouting<'_>,
) -> Result<ApplicationContent> {
    if bytes.len() > MAX_ENVELOPE {
        return Err(Error::InvalidInput);
    }
    let mut envelope = ApplicationEnvelope::decode(bytes).map_err(|_| Error::InvalidInput)?;
    if envelope.version != 1
        || envelope.encode_to_vec() != bytes
        || envelope.binding != expected.canonical()
    {
        return Err(Error::CryptoRejected);
    }
    validate_application(
        expected,
        &envelope.body,
        &envelope.attachments,
        envelope.control.as_ref(),
    )?;
    if let Some(report) = &envelope.report {
        if report.nonce.len() != crate::report_tag::REPORT_NONCE_SIZE
            || report.signature.len() != crate::report_tag::REPORT_SIGNATURE_SIZE
            || !envelope.attachments.is_empty()
            || envelope.control.is_some()
        {
            return Err(Error::CryptoRejected);
        }
    }
    Ok(ApplicationContent {
        body: std::mem::take(&mut envelope.body),
        attachments: std::mem::take(&mut envelope.attachments),
        control: envelope.control.take(),
        report: envelope.report.take(),
    })
}

/// Body-only consumers must never silently discard attachment keys.
pub fn decode_application(bytes: &[u8], expected: &RoutingBinding) -> Result<Vec<u8>> {
    decode_application_validated(bytes, &ValidatedRouting::new(expected)?)
}

pub(crate) fn decode_application_validated(
    bytes: &[u8],
    expected: &ValidatedRouting<'_>,
) -> Result<Vec<u8>> {
    let content = decode_application_content_validated(bytes, expected)?;
    if !content.attachments.is_empty() || content.control.is_some() {
        return Err(Error::InvalidInput);
    }
    Ok(content.body)
}

pub fn validate_enrollment_content(
    content: &[u8],
    identity: &[u8],
    public_key: &[u8],
) -> Result<()> {
    CredentialBinding::decode(identity)?;
    let offset = ENROLLMENT_DOMAIN.len();
    if public_key.len() != 32 || content.len() != offset + 16 + CREDENTIAL_SIZE + 32 + 32 + 8 {
        return Err(Error::InvalidInput);
    }
    // The length is exactly the sum above, so none of the splits below can fail.
    let Some((domain, rest)) = content.split_at_checked(offset) else {
        return Err(Error::InvalidInput);
    };
    let Some((nonce, rest)) = rest.split_first_chunk::<16>() else {
        return Err(Error::InvalidInput);
    };
    let Some((credential, rest)) = rest.split_at_checked(CREDENTIAL_SIZE) else {
        return Err(Error::InvalidInput);
    };
    let Some((signed_key, rest)) = rest.split_first_chunk::<32>() else {
        return Err(Error::InvalidInput);
    };
    let Some((digest, last)) = rest.split_first_chunk::<32>() else {
        return Err(Error::InvalidInput);
    };
    if domain != ENROLLMENT_DOMAIN
        || nonce.iter().all(|b| *b == 0)
        || credential != identity
        || signed_key.as_slice() != public_key
        || digest.iter().all(|b| *b == 0)
        || last.iter().all(|b| *b == 0)
    {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

#[cfg(test)]
#[path = "binding_validation_tests.rs"]
mod validation_tests;
