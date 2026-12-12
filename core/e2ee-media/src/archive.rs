/*
 * chrono-protocol
 * archive.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Portable typed experiment schema. No raw DB, live MLS state, identity keys or auth tokens.
//! Parsing is for a staging import only. Publish only after full authentication AND schema validation.
use crate::{Error, Result};
pub use chrono_protocol_codec::AttachmentManifest;
use chrono_protocol_codec::AttachmentSetValidator;
use prost::Message as ProtoMessage;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
pub const MAX_MESSAGES: u32 = 100_000;
pub const MAX_ATTACHMENTS: u32 = 10_000;
pub const MAX_BODY: usize = 8192;
const MAGIC: &[u8; 8] = b"STHIST03";
pub const MAX_MANIFEST: usize = 2048;
pub const MAX_ATTACHMENTS_PER_MESSAGE: usize = 6;

pub struct Message<'a> {
    pub thread: [u8; 16],
    pub logical: [u8; 16],
    pub utc_micros: i64,
    pub body: &'a str,
}
pub struct Attachment {
    pub thread: [u8; 16],
    pub logical: [u8; 16],
    pub manifest: AttachmentManifest,
    pub presence: Presence,
    pub thumbnail_presence: Option<Presence>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Presence {
    Included = 0,
    NotDownloaded = 1,
    Expired = 2,
    Quota = 3,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Counts {
    pub messages: u32,
    pub attachments: u32,
    pub included: u32,
    pub missing: u32,
    pub original_bytes: u64,
    pub preview_included: u32,
    pub preview_missing: u32,
    pub preview_bytes: u64,
}

fn id_valid(id: &[u8; 16]) -> bool {
    id.iter().any(|v| *v != 0)
}
fn copy_exact<R: Read, W: Write>(input: &mut R, output: &mut W, total: u64) -> Result<()> {
    let mut remaining = total;
    let mut buffer = crate::SensitiveBuffer(vec![0; 8192]);
    while remaining > 0 {
        let n = remaining.min(buffer.0.len() as u64) as usize;
        // n <= buffer.0.len() by min() above, so this get_mut never fails.
        let chunk = buffer.0.get_mut(..n).ok_or(Error::Input)?;
        input.read_exact(chunk)?;
        output.write_all(chunk)?;
        crate::sodium::wipe(chunk);
        remaining -= n as u64;
    }
    Ok(())
}

pub struct Builder<W: Write> {
    output: W,
    expected_messages: u32,
    expected_attachments: u32,
    messages: HashSet<([u8; 16], [u8; 16])>,
    attachment_count: usize,
    representations: HashMap<([u8; 16], [u8; 16]), AttachmentSetValidator>,
    failed: bool,
}
impl<W: Write> Builder<W> {
    pub fn new(mut output: W, messages: u32, attachments: u32) -> Result<Self> {
        if messages > MAX_MESSAGES || attachments > MAX_ATTACHMENTS {
            return Err(Error::Input);
        }
        output.write_all(MAGIC)?;
        output.write_all(&messages.to_be_bytes())?;
        output.write_all(&attachments.to_be_bytes())?;
        Ok(Self {
            output,
            expected_messages: messages,
            expected_attachments: attachments,
            messages: HashSet::new(),
            attachment_count: 0,
            representations: HashMap::new(),
            failed: false,
        })
    }
    /// Messages precede all attachment entries. Duplicate (thread, logical) tuples are invalid; other threads may reuse a logical ID.
    pub fn message(&mut self, message: &Message<'_>) -> Result<()> {
        if self.failed {
            return Err(Error::Rejected);
        }
        self.failed = true;
        if self.attachment_count != 0
            || self.messages.len() >= self.expected_messages as usize
            || !id_valid(&message.thread)
            || !id_valid(&message.logical)
            || message.utc_micros < 0
            || message.body.len() > MAX_BODY
            || !self.messages.insert((message.thread, message.logical))
        {
            return Err(Error::Input);
        }
        self.output.write_all(&[1])?;
        self.output.write_all(&message.thread)?;
        self.output.write_all(&message.logical)?;
        self.output.write_all(&message.utc_micros.to_be_bytes())?;
        self.output
            .write_all(&(message.body.len() as u32).to_be_bytes())?;
        self.output.write_all(message.body.as_bytes())?;
        self.failed = false;
        Ok(())
    }
    /// Original must be a read-lease snapshot. Missing originals carry a concrete reason.
    pub fn attachment<R: Read>(&mut self, item: &Attachment, original: &mut R) -> Result<()> {
        self.attachment_with_preview(item, original, &mut std::io::empty())
    }
    pub fn attachment_with_preview<R: Read, T: Read>(
        &mut self,
        item: &Attachment,
        original: &mut R,
        preview: &mut T,
    ) -> Result<()> {
        if self.failed {
            return Err(Error::Rejected);
        }
        self.failed = true;
        item.manifest.validate().map_err(|_| Error::Input)?;
        let encoded = crate::SensitiveBuffer(item.manifest.encode_to_vec());
        if item.thumbnail_presence.is_some() != item.manifest.thumbnail.is_some()
            || self.messages.len() != self.expected_messages as usize
            || self.attachment_count >= self.expected_attachments as usize
            || !self.messages.contains(&(item.thread, item.logical))
            || encoded.0.len() > MAX_MANIFEST
        {
            return Err(Error::Input);
        }
        self.representations
            .entry((item.thread, item.logical))
            .or_default()
            .push(&item.manifest)
            .map_err(|_| Error::Input)?;
        self.attachment_count += 1;
        self.output.write_all(&[2])?;
        self.output.write_all(&item.thread)?;
        self.output.write_all(&item.logical)?;
        self.output
            .write_all(&(encoded.0.len() as u32).to_be_bytes())?;
        self.output.write_all(&encoded.0)?;
        self.output.write_all(&[item.presence as u8])?;
        if let Some(presence) = item.thumbnail_presence {
            self.output.write_all(&[presence as u8])?;
        }
        if item.presence == Presence::Included {
            copy_exact(original, &mut self.output, item.manifest.plaintext_length)?;
            let mut tail = [0];
            if original.read(&mut tail)? != 0 {
                return Err(Error::Rejected);
            }
        }
        if item.thumbnail_presence == Some(Presence::Included) {
            let expected = item
                .manifest
                .thumbnail
                .as_ref()
                .ok_or(Error::Input)?
                .plaintext_length;
            copy_exact(preview, &mut self.output, expected)?;
            if preview.read(&mut [0])? != 0 {
                return Err(Error::Rejected);
            }
        }
        self.failed = false;
        Ok(())
    }
    pub fn finish(mut self) -> Result<W> {
        if self.failed
            || self.messages.len() != self.expected_messages as usize
            || self.attachment_count != self.expected_attachments as usize
        {
            return Err(Error::Rejected);
        }
        self.output.flush()?;
        Ok(self.output)
    }
}

fn bytes<const N: usize, R: Read>(input: &mut R) -> Result<[u8; N]> {
    let mut result = [0; N];
    input.read_exact(&mut result)?;
    Ok(result)
}
/// Bounded metadata sets and 8KiB body/original buffer; never reads all histories/blobs into memory.
/// This validates an already-authenticated archive lease, not a live state/identity restore.
pub fn validate<R: Read>(input: R) -> Result<Counts> {
    validate_with_manifests(input, &mut |_, _, _, _, _| Ok(()))
}

/// Staging-only observer; references cannot outlive the current record.
pub type ManifestVisitor<'a> = dyn FnMut(&[u8; 16], &[u8; 16], &AttachmentManifest, Presence, Option<Presence>) -> Result<()>
    + 'a;

/// Visitor must not expose DB/cache rows before the entire archive succeeds.
pub fn validate_with_manifests<R: Read>(
    input: R,
    visitor: &mut ManifestVisitor<'_>,
) -> Result<Counts> {
    struct Observe<'a, 'b>(&'a mut ManifestVisitor<'b>);
    impl ArchiveSink for Observe<'_, '_> {
        fn message(&mut self, _: &Message<'_>) -> Result<()> {
            Ok(())
        }
        fn content(&mut self, _: bool, _: &[u8]) -> Result<()> {
            Ok(())
        }
        fn attachment(
            &mut self,
            thread: &[u8; 16],
            logical: &[u8; 16],
            manifest: &AttachmentManifest,
            presence: Presence,
            preview: Option<Presence>,
        ) -> Result<()> {
            (self.0)(thread, logical, manifest, presence, preview)
        }
    }
    parse_into(input, &mut Observe(visitor))
}

/// Receives only staging records. Buffers are borrowed for the synchronous call;
/// an adapter must copy/encrypt them before returning. No callback may publish active rows.
pub trait ArchiveSink {
    fn message(&mut self, _message: &Message<'_>) -> Result<()> {
        Err(Error::Input)
    }
    fn attachment(
        &mut self,
        _thread: &[u8; 16],
        _logical: &[u8; 16],
        _manifest: &AttachmentManifest,
        _presence: Presence,
        _preview: Option<Presence>,
    ) -> Result<()> {
        Err(Error::Input)
    }
    fn content(&mut self, _preview: bool, _bytes: &[u8]) -> Result<()> {
        Err(Error::Input)
    }
}

pub(crate) fn parse_into<R: Read, S: ArchiveSink>(mut input: R, sink: &mut S) -> Result<Counts> {
    if &bytes::<8, _>(&mut input)? != MAGIC {
        return Err(Error::Rejected);
    }
    let messages = u32::from_be_bytes(bytes(&mut input)?);
    let attachments = u32::from_be_bytes(bytes(&mut input)?);
    if messages > MAX_MESSAGES || attachments > MAX_ATTACHMENTS {
        return Err(Error::Rejected);
    }
    let mut ids = HashSet::new();
    let mut representations: HashMap<([u8; 16], [u8; 16]), AttachmentSetValidator> = HashMap::new();
    let mut body = crate::SensitiveBuffer(vec![0; MAX_BODY]);
    for _ in 0..messages {
        if bytes::<1, _>(&mut input)? != [1] {
            return Err(Error::Rejected);
        }
        let thread = bytes(&mut input)?;
        let logical = bytes(&mut input)?;
        let utc = i64::from_be_bytes(bytes(&mut input)?);
        let len = u32::from_be_bytes(bytes(&mut input)?) as usize;
        if !id_valid(&thread)
            || !id_valid(&logical)
            || utc < 0
            || len > MAX_BODY
            || !ids.insert((thread, logical))
        {
            return Err(Error::Rejected);
        }
        // len <= MAX_BODY == body.0.len() was checked above, so this get_mut never fails.
        let body_bytes = body.0.get_mut(..len).ok_or(Error::Rejected)?;
        input.read_exact(body_bytes)?;
        let Ok(text) = std::str::from_utf8(body_bytes) else {
            crate::sodium::wipe(&mut body.0);
            return Err(Error::Rejected);
        };
        sink.message(&Message {
            thread,
            logical,
            utc_micros: utc,
            body: text,
        })?;
        crate::sodium::wipe(&mut body.0);
    }
    let mut counts = Counts {
        messages,
        attachments,
        included: 0,
        missing: 0,
        original_bytes: 0,
        preview_included: 0,
        preview_missing: 0,
        preview_bytes: 0,
    };
    for _ in 0..attachments {
        if bytes::<1, _>(&mut input)? != [2] {
            return Err(Error::Rejected);
        }
        let thread = bytes(&mut input)?;
        let logical = bytes(&mut input)?;
        let manifest_len = u32::from_be_bytes(bytes(&mut input)?) as usize;
        if manifest_len == 0 || manifest_len > MAX_MANIFEST {
            return Err(Error::Rejected);
        }
        let mut encoded = crate::SensitiveBuffer(vec![0; manifest_len]);
        input.read_exact(&mut encoded.0)?;
        let manifest =
            AttachmentManifest::decode(encoded.0.as_slice()).map_err(|_| Error::Rejected)?;
        manifest.validate().map_err(|_| Error::Rejected)?;
        let canonical = crate::SensitiveBuffer(manifest.encode_to_vec());
        if encoded.0 != canonical.0 {
            return Err(Error::Rejected);
        }
        let len = manifest.plaintext_length;
        let presence = bytes::<1, _>(&mut input)?[0];
        let preview_presence = if manifest.thumbnail.is_some() {
            let value = bytes::<1, _>(&mut input)?[0];
            if value > 3 {
                return Err(Error::Rejected);
            }
            Some(value)
        } else {
            None
        };
        if !ids.contains(&(thread, logical)) || presence > 3 {
            return Err(Error::Rejected);
        }
        representations
            .entry((thread, logical))
            .or_default()
            .push(&manifest)
            .map_err(|_| Error::Rejected)?;
        sink.attachment(
            &thread,
            &logical,
            &manifest,
            to_presence(presence),
            preview_presence.map(to_presence),
        )?;
        if presence == 0 {
            copy_to_sink(&mut input, sink, false, len)?;
            counts.included += 1;
            counts.original_bytes += len;
        } else {
            counts.missing += 1;
        }
        if let Some(value) = preview_presence {
            if value == 0 {
                let len = manifest
                    .thumbnail
                    .as_ref()
                    .ok_or(Error::Rejected)?
                    .plaintext_length;
                copy_to_sink(&mut input, sink, true, len)?;
                counts.preview_included += 1;
                counts.preview_bytes += len;
            } else {
                counts.preview_missing += 1;
            }
        }
    }
    if input.read(&mut [0])? != 0 {
        return Err(Error::Rejected);
    }
    Ok(counts)
}

fn to_presence(value: u8) -> Presence {
    match value {
        0 => Presence::Included,
        1 => Presence::NotDownloaded,
        2 => Presence::Expired,
        _ => Presence::Quota,
    }
}

fn copy_to_sink<R: Read, S: ArchiveSink>(
    input: &mut R,
    sink: &mut S,
    preview: bool,
    mut total: u64,
) -> Result<()> {
    let mut buffer = crate::SensitiveBuffer(vec![0; 8192]);
    while total > 0 {
        let n = total.min(buffer.0.len() as u64) as usize;
        // n <= buffer.0.len() by min() above, so this get_mut never fails.
        let chunk = buffer.0.get_mut(..n).ok_or(Error::Input)?;
        input.read_exact(chunk)?;
        sink.content(preview, chunk)?;
        crate::sodium::wipe(chunk);
        total -= n as u64;
    }
    Ok(())
}
