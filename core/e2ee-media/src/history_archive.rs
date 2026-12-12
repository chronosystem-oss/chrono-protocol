/*
 * chrono-protocol
 * history_archive.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! STHIST04: portable private history plus unchanged verified remote ciphertext.
use crate::{archive::Presence, Binding, Error, Purpose, Result};
pub use chrono_protocol_codec::history::{HistoryMessage, MAX_HISTORY_RECORD};
use prost::Message;
use std::{
    collections::{HashMap, HashSet},
    io::{Read, Write},
};
const MAGIC: &[u8; 8] = b"STHIST04";
pub const MAX_MESSAGES: u32 = 100_000;
pub const MAX_ATTACHMENTS: usize = 10_000;
pub const MAX_FILES: u32 = 20_000;
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    Original = 1,
    Preview = 2,
    Draft = 3,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct FileReference {
    pub thread_id: String,
    pub message_id: String,
    pub kind: Kind,
    pub reference: Vec<u8>,
}
pub(crate) struct Expected {
    pub(crate) length: u64,
    plain_length: u64,
    digest: Option<[u8; 32]>,
    key: crate::SensitiveBuffer,
    binding: Option<Binding>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Counts {
    pub messages: u32,
    pub files: u32,
    pub included: u32,
    pub missing: u32,
    pub ciphertext_bytes: u64,
    pub draft_bytes: u64,
}
#[derive(Default)]
pub(crate) struct Plan {
    pub(crate) messages: HashSet<(String, String)>,
    logicals: HashSet<(String, Vec<u8>)>,
    pub(crate) files: HashMap<FileReference, Expected>,
    pub(crate) attachments: usize,
}
fn cipher_length(plain: u64) -> Result<u64> {
    let chunks = plain.div_ceil(crate::CHUNK as u64).max(1);
    plain.checked_add(44 + chunks * 21).ok_or(Error::Input)
}
impl Plan {
    pub(crate) fn message(&mut self, message: &HistoryMessage) -> Result<()> {
        message.validate().map_err(|_| Error::Rejected)?;
        if !self
            .messages
            .insert((message.thread_id.clone(), message.message_id.clone()))
        {
            return Err(Error::Rejected);
        }
        if let Some(logical) = &message.e2ee_logical_id {
            if !self
                .logicals
                .insert((message.thread_id.clone(), logical.clone()))
            {
                return Err(Error::Rejected);
            }
        }
        self.attachments += message.attachments.len() + message.draft_attachments.len();
        if self.attachments > MAX_ATTACHMENTS {
            return Err(Error::Rejected);
        }
        for item in &message.attachments {
            self.remote(
                message,
                Kind::Original,
                &item.representation_id,
                &item.content_key,
                &item.cipher_sha256,
                item.plaintext_length,
            )?;
            if let Some(p) = &item.thumbnail {
                self.remote(
                    message,
                    Kind::Preview,
                    &p.representation_id,
                    &p.content_key,
                    &p.cipher_sha256,
                    p.plaintext_length,
                )?;
            }
        }
        for item in &message.draft_attachments {
            let reference = FileReference {
                thread_id: message.thread_id.clone(),
                message_id: message.message_id.clone(),
                kind: Kind::Draft,
                reference: item.local_attachment_id.as_bytes().to_vec(),
            };
            if self
                .files
                .insert(
                    reference,
                    Expected {
                        length: item.plaintext_length,
                        plain_length: item.plaintext_length,
                        digest: None,
                        key: crate::SensitiveBuffer(Vec::new()),
                        binding: None,
                    },
                )
                .is_some()
            {
                return Err(Error::Rejected);
            }
        }
        if self.files.len() > MAX_FILES as usize {
            return Err(Error::Rejected);
        }
        Ok(())
    }
    fn remote(
        &mut self,
        message: &HistoryMessage,
        kind: Kind,
        representation: &[u8],
        key: &[u8],
        digest: &[u8],
        length: u64,
    ) -> Result<()> {
        let context = message
            .media_binding_context
            .as_ref()
            .ok_or(Error::Rejected)?;
        let mut binding = [0; 65];
        binding[..49].copy_from_slice(context);
        binding[49..].copy_from_slice(representation);
        let binding = Binding(binding);
        binding.validate()?;
        let reference = FileReference {
            thread_id: message.thread_id.clone(),
            message_id: message.message_id.clone(),
            kind,
            reference: representation.to_vec(),
        };
        if self
            .files
            .insert(
                reference,
                Expected {
                    length: cipher_length(length)?,
                    plain_length: length,
                    digest: Some(digest.try_into().map_err(|_| Error::Rejected)?),
                    key: crate::SensitiveBuffer(key.to_vec()),
                    binding: Some(binding),
                },
            )
            .is_some()
        {
            return Err(Error::Rejected);
        }
        Ok(())
    }
}
fn bytes<const N: usize, R: Read>(input: &mut R) -> Result<[u8; N]> {
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}
fn id_write<W: Write>(out: &mut W, bytes: &[u8]) -> Result<()> {
    if bytes.is_empty() || bytes.len() > 128 {
        return Err(Error::Input);
    }
    out.write_all(&[bytes.len() as u8])?;
    out.write_all(bytes)?;
    Ok(())
}
fn id_read<R: Read>(input: &mut R) -> Result<Vec<u8>> {
    let n = bytes::<1, _>(input)?[0] as usize;
    if n == 0 || n > 128 {
        return Err(Error::Rejected);
    }
    let mut value = vec![0; n];
    input.read_exact(&mut value)?;
    Ok(value)
}
pub(crate) fn reference_write<W: Write>(
    out: &mut W,
    item: &FileReference,
    presence: Presence,
) -> Result<()> {
    out.write_all(&[2])?;
    id_write(out, item.thread_id.as_bytes())?;
    id_write(out, item.message_id.as_bytes())?;
    out.write_all(&[item.kind as u8])?;
    id_write(out, &item.reference)?;
    out.write_all(&[presence as u8])?;
    Ok(())
}
fn reference_read<R: Read>(input: &mut R) -> Result<(FileReference, Presence)> {
    if bytes::<1, _>(input)? != [2] {
        return Err(Error::Rejected);
    }
    let thread_id = String::from_utf8(id_read(input)?).map_err(|_| Error::Rejected)?;
    let message_id = String::from_utf8(id_read(input)?).map_err(|_| Error::Rejected)?;
    let kind = match bytes::<1, _>(input)?[0] {
        1 => Kind::Original,
        2 => Kind::Preview,
        3 => Kind::Draft,
        _ => return Err(Error::Rejected),
    };
    let reference = id_read(input)?;
    let presence = match bytes::<1, _>(input)?[0] {
        0 => Presence::Included,
        1 => Presence::NotDownloaded,
        2 => Presence::Expired,
        3 => Presence::Quota,
        _ => return Err(Error::Rejected),
    };
    Ok((
        FileReference {
            thread_id,
            message_id,
            kind,
            reference,
        },
        presence,
    ))
}
struct Tee<R, W> {
    input: R,
    out: W,
    hash: crate::sodium::Digest,
}
impl<R: Read, W: Write> Read for Tee<R, W> {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        let n = self.input.read(bytes)?;
        // A Read that reports n > bytes.len() is broken; fail as an I/O error.
        let filled = bytes
            .get(..n)
            .ok_or_else(|| std::io::Error::other("read overran buffer"))?;
        self.hash
            .update(filled)
            .map_err(|_| std::io::Error::other("provider rejected"))?;
        self.out.write_all(filled)?;
        Ok(n)
    }
}
pub(crate) fn copy_checked<R: Read, W: Write>(
    input: &mut R,
    out: &mut W,
    expected: &Expected,
) -> Result<()> {
    let mut limited = input.take(expected.length);
    if let Some(digest) = &expected.digest {
        let mut tee = Tee {
            input: &mut limited,
            out,
            hash: crate::sodium::Digest::new()?,
        };
        let key: &[u8; 32] = expected
            .key
            .0
            .as_slice()
            .try_into()
            .map_err(|_| Error::Rejected)?;
        crate::open(
            &mut tee,
            std::io::sink(),
            key,
            expected.binding.as_ref().ok_or(Error::Rejected)?,
            Purpose::Media,
            expected.plain_length,
        )?;
        if !crate::sodium::digest_equal(&tee.hash.finish()?, digest) {
            return Err(Error::Rejected);
        }
    } else {
        let mut buffer = crate::SensitiveBuffer(vec![0; 8192]);
        while limited.limit() > 0 {
            let n = limited.read(&mut buffer.0)?;
            if n == 0 {
                return Err(Error::Rejected);
            }
            // n <= buffer.0.len() for an honest Read; a larger n is an I/O failure.
            let filled = buffer.0.get_mut(..n).ok_or(Error::Io)?;
            out.write_all(filled)?;
            crate::sodium::wipe(filled);
        }
    }
    if limited.limit() != 0 {
        return Err(Error::Rejected);
    }
    Ok(())
}
pub struct Builder<W: Write> {
    out: W,
    plan: Plan,
    expected_messages: u32,
    expected_files: u32,
    files: HashSet<FileReference>,
    failed: bool,
}
/// Metadata-only size validation for a confirmed immutable snapshot. It never
/// substitutes for the SDK verification performed by Builder::file.
pub struct Measurement {
    plan: Plan,
    files: HashSet<FileReference>,
    messages: u32,
    expected_files: u32,
    total: u64,
    failed: bool,
}
impl Measurement {
    pub fn new(messages: u32, files: u32) -> Result<Self> {
        if messages > MAX_MESSAGES || files > MAX_FILES {
            return Err(Error::Input);
        }
        Ok(Self {
            plan: Plan::default(),
            files: HashSet::new(),
            messages,
            expected_files: files,
            total: 16,
            failed: false,
        })
    }
    fn add(&mut self, amount: u64) -> Result<()> {
        self.total = self
            .total
            .checked_add(amount)
            .filter(|v| *v <= crate::ARCHIVE_LIMIT)
            .ok_or(Error::Input)?;
        Ok(())
    }
    pub fn message(&mut self, value: &HistoryMessage) -> Result<()> {
        if self.failed {
            return Err(Error::Rejected);
        }
        self.failed = true;
        if !self.files.is_empty() || self.plan.messages.len() >= self.messages as usize {
            return Err(Error::Rejected);
        }
        self.plan.message(value)?;
        self.add(5 + value.encoded_len() as u64)?;
        self.failed = false;
        Ok(())
    }
    pub fn file(&mut self, reference: &FileReference, presence: Presence) -> Result<()> {
        if self.failed {
            return Err(Error::Rejected);
        }
        self.failed = true;
        if self.plan.messages.len() != self.messages as usize
            || self.files.len() >= self.expected_files as usize
            || !self.files.insert(reference.clone())
        {
            return Err(Error::Rejected);
        }
        let length = self
            .plan
            .files
            .get(reference)
            .ok_or(Error::Rejected)?
            .length;
        self.add(
            6 + reference.thread_id.len() as u64
                + reference.message_id.len() as u64
                + reference.reference.len() as u64,
        )?;
        if presence == Presence::Included {
            self.add(length)?;
        }
        self.failed = false;
        Ok(())
    }
    pub fn finish(self) -> Result<u64> {
        if self.failed
            || self.plan.messages.len() != self.messages as usize
            || self.plan.files.len() != self.expected_files as usize
            || self.files.len() != self.expected_files as usize
        {
            return Err(Error::Rejected);
        }
        Ok(self.total)
    }
}
impl<W: Write> Builder<W> {
    pub fn new(mut out: W, messages: u32, files: u32) -> Result<Self> {
        if messages > MAX_MESSAGES || files > MAX_FILES {
            return Err(Error::Input);
        }
        out.write_all(MAGIC)?;
        out.write_all(&messages.to_be_bytes())?;
        out.write_all(&files.to_be_bytes())?;
        Ok(Self {
            out,
            plan: Plan::default(),
            expected_messages: messages,
            expected_files: files,
            files: HashSet::new(),
            failed: false,
        })
    }
    pub fn message(&mut self, message: &HistoryMessage) -> Result<()> {
        if self.failed {
            return Err(Error::Rejected);
        }
        self.failed = true;
        if !self.files.is_empty() || self.plan.messages.len() >= self.expected_messages as usize {
            return Err(Error::Input);
        }
        self.plan.message(message)?;
        let encoded = crate::SensitiveBuffer(message.encode_to_vec());
        self.out.write_all(&[1])?;
        self.out
            .write_all(&(encoded.0.len() as u32).to_be_bytes())?;
        self.out.write_all(&encoded.0)?;
        self.failed = false;
        Ok(())
    }
    pub fn file<R: Read>(
        &mut self,
        reference: &FileReference,
        presence: Presence,
        input: &mut R,
    ) -> Result<()> {
        if self.failed {
            return Err(Error::Rejected);
        }
        self.failed = true;
        if self.plan.messages.len() != self.expected_messages as usize
            || self.files.len() >= self.expected_files as usize
            || !self.files.insert(reference.clone())
        {
            return Err(Error::Input);
        }
        let expected = self.plan.files.get(reference).ok_or(Error::Rejected)?;
        reference_write(&mut self.out, reference, presence)?;
        if presence == Presence::Included {
            copy_checked(input, &mut self.out, expected)?;
            if input.read(&mut [0])? != 0 {
                return Err(Error::Rejected);
            }
        }
        self.failed = false;
        Ok(())
    }
    pub fn finish(mut self) -> Result<W> {
        if self.failed
            || self.plan.messages.len() != self.expected_messages as usize
            || self.plan.files.len() != self.expected_files as usize
            || self.files.len() != self.expected_files as usize
        {
            return Err(Error::Rejected);
        }
        self.out.flush()?;
        Ok(self.out)
    }
}
/// Staging only; file bytes remain invisible and remote bytes are the original
/// immutable ciphertext, while draft bytes are private plaintext inside archive.
pub trait HistorySink {
    fn message(&mut self, _: &HistoryMessage) -> Result<()> {
        Err(Error::Input)
    }
    fn file_begin(&mut self, _: &FileReference, _: Presence, _: u64) -> Result<()> {
        Err(Error::Input)
    }
    fn file_chunk(&mut self, _: &[u8]) -> Result<()> {
        Err(Error::Input)
    }
    fn file_end(&mut self) -> Result<()> {
        Err(Error::Input)
    }
}
struct SinkWriter<'a, S>(&'a mut S);
impl<S: HistorySink> Write for SinkWriter<'_, S> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        // Native decrypt reads ciphertext at most one1MiB record; split callback buffers.
        for chunk in bytes.chunks(8192) {
            self.0
                .file_chunk(chunk)
                .map_err(|_| std::io::Error::other("staging rejected"))?;
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
pub fn parse_into<R: Read, S: HistorySink>(
    mut input: R,
    sink: &mut S,
    verified_owner: &str,
) -> Result<Counts> {
    if &bytes::<8, _>(&mut input)? != MAGIC {
        return Err(Error::Rejected);
    }
    let messages = u32::from_be_bytes(bytes(&mut input)?);
    let files = u32::from_be_bytes(bytes(&mut input)?);
    if messages > MAX_MESSAGES || files > MAX_FILES {
        return Err(Error::Rejected);
    }
    let mut plan = Plan::default();
    for _ in 0..messages {
        if bytes::<1, _>(&mut input)? != [1] {
            return Err(Error::Rejected);
        }
        let len = u32::from_be_bytes(bytes(&mut input)?) as usize;
        if len == 0 || len > MAX_HISTORY_RECORD {
            return Err(Error::Rejected);
        }
        let mut encoded = crate::SensitiveBuffer(vec![0; len]);
        input.read_exact(&mut encoded.0)?;
        let message = HistoryMessage::decode_canonical(&encoded.0).map_err(|_| Error::Rejected)?;
        message
            .validate_for_owner(verified_owner)
            .map_err(|_| Error::Rejected)?;
        plan.message(&message)?;
        sink.message(&message)?;
    }
    if plan.files.len() != files as usize {
        return Err(Error::Rejected);
    }
    let mut seen = HashSet::new();
    let mut counts = Counts {
        messages,
        files,
        included: 0,
        missing: 0,
        ciphertext_bytes: 0,
        draft_bytes: 0,
    };
    for _ in 0..files {
        let (reference, presence) = reference_read(&mut input)?;
        if !seen.insert(reference.clone()) {
            return Err(Error::Rejected);
        }
        let expected = plan.files.get(&reference).ok_or(Error::Rejected)?;
        sink.file_begin(&reference, presence, expected.length)?;
        if presence == Presence::Included {
            copy_checked(&mut input, &mut SinkWriter(sink), expected)?;
            counts.included += 1;
            if reference.kind == Kind::Draft {
                counts.draft_bytes += expected.length;
            } else {
                counts.ciphertext_bytes += expected.length;
            }
        } else {
            counts.missing += 1;
        }
        sink.file_end()?;
    }
    if input.read(&mut [0])? != 0 {
        return Err(Error::Rejected);
    }
    Ok(counts)
}
