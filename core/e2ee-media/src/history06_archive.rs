/*
 * chrono-protocol
 * history06_archive.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/27.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! STHIST06: canonical v1 + separately bound legacy file metadata/bytes.
use crate::{
    archive::Presence, history_archive as old, history_export::Layout,
    history_roster_archive::HistoryConversation, Error, Result, SensitiveBuffer,
};
use chrono_protocol_codec::{
    history06::{History06Message, LegacyLimits, LegacyRole, ARCHIVE_MAGIC, MAX_HISTORY06_RECORD},
    history_roster::{MAX_CONVERSATIONS, MAX_CONVERSATION_RECORD},
};
use prost::Message;
use std::{
    collections::{HashMap, HashSet},
    io::{Read, Write},
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Limits {
    pub original_bytes: u64,
    pub preview_bytes: u64,
}
impl Limits {
    pub fn protocol(self) -> Result<LegacyLimits> {
        if self.original_bytes == 0
            || self.preview_bytes == 0
            || self.original_bytes > crate::ARCHIVE_LIMIT
            || self.preview_bytes > crate::ARCHIVE_LIMIT
        {
            return Err(Error::Input);
        }
        Ok(LegacyLimits {
            original_bytes: self.original_bytes,
            preview_bytes: self.preview_bytes,
        })
    }
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct FileReference {
    pub thread_id: String,
    pub message_id: String,
    pub kind: u8,
    pub reference: Vec<u8>,
}
impl FileReference {
    fn old(&self) -> Result<old::FileReference> {
        let kind = match self.kind {
            1 => old::Kind::Original,
            2 => old::Kind::Preview,
            3 => old::Kind::Draft,
            _ => return Err(Error::Rejected),
        };
        Ok(old::FileReference {
            thread_id: self.thread_id.clone(),
            message_id: self.message_id.clone(),
            kind,
            reference: self.reference.clone(),
        })
    }
}
struct LegacyExpected {
    presence: Presence,
    length: u64,
    digest: Option<[u8; 32]>,
    binding: SensitiveBuffer,
}
pub struct Measurement {
    common: old::Plan,
    legacy: HashMap<FileReference, LegacyExpected>,
    local_tokens: HashSet<Vec<u8>>,
    threads: HashSet<String>,
    seen: HashSet<FileReference>,
    layout: Layout,
    archive_id: [u8; 16],
    limits: Limits,
    legacy_count: usize,
    size: u64,
    started: bool,
    failed: bool,
}
impl Measurement {
    pub fn new(layout: Layout, archive_id: [u8; 16], limits: Limits) -> Result<Self> {
        limits.protocol()?;
        if archive_id.iter().all(|b| *b == 0)
            || layout.conversations > MAX_CONVERSATIONS
            || layout.messages > old::MAX_MESSAGES
            || layout.files > old::MAX_FILES
        {
            return Err(Error::Input);
        }
        Ok(Self {
            common: old::Plan::default(),
            legacy: HashMap::new(),
            local_tokens: HashSet::new(),
            threads: HashSet::new(),
            seen: HashSet::new(),
            layout,
            archive_id,
            limits,
            legacy_count: 0,
            size: 36,
            started: false,
            failed: false,
        })
    }
    fn add(&mut self, count: u64) -> Result<()> {
        self.size = self
            .size
            .checked_add(count)
            .filter(|v| *v <= crate::ARCHIVE_LIMIT)
            .ok_or(Error::Input)?;
        Ok(())
    }
    pub fn conversation(&mut self, value: &HistoryConversation) -> Result<()> {
        if self.failed || self.started {
            self.failed = true;
            return Err(Error::Rejected);
        }
        self.failed = true;
        value.validate().map_err(|_| Error::Rejected)?;
        if self.threads.len() >= self.layout.conversations as usize
            || !self.threads.insert(value.thread_id.clone())
        {
            return Err(Error::Rejected);
        }
        self.add(5 + value.encoded_len() as u64)?;
        self.failed = false;
        Ok(())
    }
    pub fn message(&mut self, value: &History06Message) -> Result<()> {
        if self.failed {
            return Err(Error::Rejected);
        }
        self.failed = true;
        self.started = true;
        if self.threads.len() != self.layout.conversations as usize
            || self.common.messages.len() >= self.layout.messages as usize
            || !self.seen.is_empty()
            || value.archive_local_id.as_slice() != self.archive_id
        {
            return Err(Error::Rejected);
        }
        let common = value
            .validate(self.limits.protocol()?)
            .map_err(|_| Error::Rejected)?;
        if !self.threads.contains(&common.thread_id) {
            return Err(Error::Rejected);
        }
        self.common.message(&common)?;
        self.legacy_count = self
            .legacy_count
            .checked_add(
                value.legacy_attachments.len() + value.unresolved_attachment_count as usize,
            )
            .ok_or(Error::Rejected)?;
        if self.common.attachments + self.legacy_count > old::MAX_ATTACHMENTS {
            return Err(Error::Rejected);
        }
        for (index, attachment) in value.legacy_attachments.iter().enumerate() {
            for (role, representation) in [
                (LegacyRole::Original, attachment.original.as_ref()),
                (LegacyRole::Preview, attachment.preview.as_ref()),
            ] {
                let Some(representation) = representation else {
                    continue;
                };
                let reference = FileReference {
                    thread_id: common.thread_id.clone(),
                    message_id: common.message_id.clone(),
                    kind: role as u8,
                    reference: attachment.original_attachment_id.as_bytes().to_vec(),
                };
                let expected = if let Some(included) = &representation.included {
                    if !self.local_tokens.insert(included.local_reference.clone()) {
                        return Err(Error::Rejected);
                    }
                    LegacyExpected {
                        presence: Presence::Included,
                        length: included.measured_length,
                        digest: Some(
                            included
                                .measured_sha256
                                .as_slice()
                                .try_into()
                                .map_err(|_| Error::Rejected)?,
                        ),
                        binding: SensitiveBuffer(
                            value
                                .binding_for(index, role, self.limits.protocol()?)
                                .map_err(|_| Error::Rejected)?
                                .as_bytes()
                                .to_vec(),
                        ),
                    }
                } else {
                    let presence = presence(
                        representation
                            .missing
                            .as_ref()
                            .ok_or(Error::Rejected)?
                            .reason as u8,
                    )?;
                    LegacyExpected {
                        presence,
                        length: 0,
                        digest: None,
                        binding: SensitiveBuffer(Vec::new()),
                    }
                };
                if self.legacy.insert(reference, expected).is_some() {
                    return Err(Error::Rejected);
                }
            }
        }
        if self.common.files.len() + self.legacy.len() > old::MAX_FILES as usize {
            return Err(Error::Rejected);
        }
        self.add(5 + value.encoded_len() as u64)?;
        self.failed = false;
        Ok(())
    }
    fn header(&self, reference: &FileReference, presence: Presence) -> Result<SensitiveBuffer> {
        let mut bytes = SensitiveBuffer(vec![2]);
        for id in [
            reference.thread_id.as_bytes(),
            reference.message_id.as_bytes(),
        ] {
            field(&mut bytes.0, id)?;
        }
        bytes.0.push(reference.kind);
        field(&mut bytes.0, &reference.reference)?;
        bytes.0.push(presence as u8);
        if matches!(reference.kind, 4 | 5) {
            let expected = self.legacy.get(reference).ok_or(Error::Rejected)?;
            if expected.presence != presence {
                return Err(Error::Rejected);
            }
            let binding_length =
                u16::try_from(expected.binding.0.len()).map_err(|_| Error::Rejected)?;
            bytes.0.extend_from_slice(&binding_length.to_be_bytes());
            bytes.0.extend_from_slice(&expected.binding.0);
        } else {
            self.common
                .files
                .get(&reference.old()?)
                .ok_or(Error::Rejected)?;
        }
        Ok(bytes)
    }
    fn length(&self, reference: &FileReference) -> Result<u64> {
        if matches!(reference.kind, 4 | 5) {
            Ok(self.legacy.get(reference).ok_or(Error::Rejected)?.length)
        } else {
            Ok(self
                .common
                .files
                .get(&reference.old()?)
                .ok_or(Error::Rejected)?
                .length)
        }
    }
    pub fn file(&mut self, reference: &FileReference, presence: Presence) -> Result<()> {
        if self.failed {
            return Err(Error::Rejected);
        }
        self.failed = true;
        if self.common.messages.len() != self.layout.messages as usize
            || self.threads.len() != self.layout.conversations as usize
            || self.seen.len() >= self.layout.files as usize
            || !self.seen.insert(reference.clone())
        {
            return Err(Error::Rejected);
        }
        let header = self.header(reference, presence)?;
        self.add(header.0.len() as u64)?;
        if presence == Presence::Included {
            self.add(self.length(reference)?)?;
        }
        self.failed = false;
        Ok(())
    }
    fn complete(&self) -> Result<()> {
        if self.failed
            || self.threads.len() != self.layout.conversations as usize
            || self.common.messages.len() != self.layout.messages as usize
            || self.seen.len() != self.layout.files as usize
            || self.common.files.len() + self.legacy.len() != self.layout.files as usize
        {
            return Err(Error::Rejected);
        }
        Ok(())
    }
    pub fn finish(self) -> Result<u64> {
        self.complete()?;
        Ok(self.size)
    }
    fn copy<R: Read, W: Write>(
        &self,
        reference: &FileReference,
        input: &mut R,
        output: &mut W,
    ) -> Result<()> {
        if !matches!(reference.kind, 4 | 5) {
            return old::copy_checked(
                input,
                output,
                self.common
                    .files
                    .get(&reference.old()?)
                    .ok_or(Error::Rejected)?,
            );
        }
        let expected = self.legacy.get(reference).ok_or(Error::Rejected)?;
        let digest = expected.digest.as_ref().ok_or(Error::Rejected)?;
        let mut limited = input.take(expected.length);
        let mut hash = crate::sodium::Digest::new()?;
        let mut bytes = SensitiveBuffer(vec![0; 8192]);
        while limited.limit() > 0 {
            let count = limited.read(&mut bytes.0)?;
            if count == 0 {
                return Err(Error::Rejected);
            }
            // count <= bytes.0.len() for an honest Read; a larger count is an I/O failure.
            let filled = bytes.0.get_mut(..count).ok_or(Error::Io)?;
            hash.update(filled)?;
            output.write_all(filled)?;
            crate::sodium::wipe(filled);
        }
        if !crate::sodium::digest_equal(&hash.finish()?, digest) {
            return Err(Error::Rejected);
        }
        Ok(())
    }
}
pub struct Builder<W: Write> {
    output: W,
    measurement: Measurement,
}
impl<W: Write> Builder<W> {
    pub fn new(
        mut output: W,
        layout: Layout,
        archive_id: [u8; 16],
        limits: Limits,
    ) -> Result<Self> {
        let measurement = Measurement::new(layout, archive_id, limits)?;
        output.write_all(ARCHIVE_MAGIC)?;
        for count in [layout.conversations, layout.messages, layout.files] {
            output.write_all(&count.to_be_bytes())?;
        }
        output.write_all(&archive_id)?;
        Ok(Self {
            output,
            measurement,
        })
    }
    pub fn conversation(&mut self, value: &HistoryConversation) -> Result<()> {
        self.measurement.conversation(value)?;
        self.measurement.failed = true;
        let bytes = SensitiveBuffer(value.encode_to_vec());
        record(&mut self.output, 3, &bytes.0)?;
        self.measurement.failed = false;
        Ok(())
    }
    pub fn message(&mut self, value: &History06Message) -> Result<()> {
        self.measurement.message(value)?;
        self.measurement.failed = true;
        let bytes = SensitiveBuffer(value.encode_to_vec());
        record(&mut self.output, 1, &bytes.0)?;
        self.measurement.failed = false;
        Ok(())
    }
    pub fn file<R: Read>(
        &mut self,
        reference: &FileReference,
        presence: Presence,
        input: &mut R,
    ) -> Result<()> {
        self.measurement.file(reference, presence)?;
        self.measurement.failed = true;
        self.output
            .write_all(&self.measurement.header(reference, presence)?.0)?;
        if presence == Presence::Included {
            self.measurement.copy(reference, input, &mut self.output)?;
            if input.read(&mut [0])? != 0 {
                return Err(Error::Rejected);
            }
        }
        self.measurement.failed = false;
        Ok(())
    }
    pub fn finish(mut self) -> Result<W> {
        self.measurement.complete()?;
        self.output.flush()?;
        Ok(self.output)
    }
}
pub trait HistorySink {
    fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
        Err(Error::Input)
    }
    fn message(&mut self, _: &History06Message) -> Result<()> {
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
#[derive(Debug, PartialEq, Eq)]
pub struct Counts {
    pub conversations: u32,
    pub messages: u32,
    pub files: u32,
    pub included: u32,
    pub missing: u32,
}
fn field<W: Write>(output: &mut W, value: &[u8]) -> Result<()> {
    if value.is_empty() || value.len() > 128 {
        return Err(Error::Rejected);
    }
    output.write_all(&[value.len() as u8])?;
    output.write_all(value)?;
    Ok(())
}
fn read<const N: usize, R: Read>(input: &mut R) -> Result<[u8; N]> {
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}
fn read_field<R: Read>(input: &mut R) -> Result<Vec<u8>> {
    let count = read::<1, _>(input)?[0] as usize;
    if count == 0 || count > 128 {
        return Err(Error::Rejected);
    }
    let mut bytes = vec![0; count];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}
pub(crate) fn presence(value: u8) -> Result<Presence> {
    match value {
        0 => Ok(Presence::Included),
        1 => Ok(Presence::NotDownloaded),
        2 => Ok(Presence::Expired),
        3 => Ok(Presence::Quota),
        _ => Err(Error::Rejected),
    }
}
fn read_reference<R: Read>(input: &mut R) -> Result<(FileReference, Presence)> {
    if read::<1, _>(input)? != [2] {
        return Err(Error::Rejected);
    }
    let thread_id = String::from_utf8(read_field(input)?).map_err(|_| Error::Rejected)?;
    let message_id = String::from_utf8(read_field(input)?).map_err(|_| Error::Rejected)?;
    let kind = read::<1, _>(input)?[0];
    if !(1..=5).contains(&kind) {
        return Err(Error::Rejected);
    }
    let reference = read_field(input)?;
    let presence = presence(read::<1, _>(input)?[0])?;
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
fn read_record<R: Read>(input: &mut R, tag: u8, maximum: usize) -> Result<SensitiveBuffer> {
    if read::<1, _>(input)? != [tag] {
        return Err(Error::Rejected);
    }
    let length = u32::from_be_bytes(read(input)?) as usize;
    if length == 0 || length > maximum {
        return Err(Error::Rejected);
    }
    let mut bytes = SensitiveBuffer(vec![0; length]);
    input.read_exact(&mut bytes.0)?;
    Ok(bytes)
}
fn record<W: Write>(out: &mut W, tag: u8, value: &[u8]) -> Result<()> {
    out.write_all(&[tag])?;
    out.write_all(&(value.len() as u32).to_be_bytes())?;
    out.write_all(value)?;
    Ok(())
}
struct SinkWriter<'a, S>(&'a mut S);
impl<S: HistorySink> Write for SinkWriter<'_, S> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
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
    owner: &str,
    limits: Limits,
) -> Result<Counts> {
    if &read::<8, _>(&mut input)? != ARCHIVE_MAGIC {
        return Err(Error::Rejected);
    }
    let layout = Layout {
        conversations: u32::from_be_bytes(read(&mut input)?),
        messages: u32::from_be_bytes(read(&mut input)?),
        files: u32::from_be_bytes(read(&mut input)?),
    };
    let archive_id = read(&mut input)?;
    let mut plan = Measurement::new(layout, archive_id, limits)?;
    for _ in 0..layout.conversations {
        let bytes = read_record(&mut input, 3, MAX_CONVERSATION_RECORD)?;
        let value = HistoryConversation::decode_canonical(&bytes.0).map_err(|_| Error::Rejected)?;
        plan.conversation(&value)?;
        sink.conversation(&value)?;
    }
    for _ in 0..layout.messages {
        let bytes = read_record(&mut input, 1, MAX_HISTORY06_RECORD)?;
        let value = History06Message::decode_canonical(&bytes.0, limits.protocol()?)
            .map_err(|_| Error::Rejected)?;
        value
            .validate_for_owner(owner, limits.protocol()?)
            .map_err(|_| Error::Rejected)?;
        plan.message(&value)?;
        sink.message(&value)?;
    }
    if plan.common.files.len() + plan.legacy.len() != layout.files as usize {
        return Err(Error::Rejected);
    }
    let mut counts = Counts {
        conversations: layout.conversations,
        messages: layout.messages,
        files: layout.files,
        included: 0,
        missing: 0,
    };
    for _ in 0..layout.files {
        let (reference, presence) = read_reference(&mut input)?;
        plan.file(&reference, presence)?;
        if matches!(reference.kind, 4 | 5) {
            let length = u16::from_be_bytes(read(&mut input)?) as usize;
            let expected = &plan
                .legacy
                .get(&reference)
                .ok_or(Error::Rejected)?
                .binding
                .0;
            if length != expected.len() {
                return Err(Error::Rejected);
            }
            let mut binding = SensitiveBuffer(vec![0; length]);
            input.read_exact(&mut binding.0)?;
            if binding.0 != *expected {
                return Err(Error::Rejected);
            }
        }
        sink.file_begin(&reference, presence, plan.length(&reference)?)?;
        if presence == Presence::Included {
            plan.copy(&reference, &mut input, &mut SinkWriter(sink))?;
            counts.included += 1;
        } else {
            counts.missing += 1;
        }
        sink.file_end()?;
    }
    plan.complete()?;
    if input.read(&mut [0])? != 0 {
        return Err(Error::Rejected);
    }
    Ok(counts)
}
pub trait StagingSink: HistorySink {
    fn begin(&mut self) -> Result<()>;
    fn commit(&mut self, counts: &Counts) -> Result<()>;
    fn abort(&mut self);
}
#[allow(clippy::too_many_arguments)]
pub fn restore_stream<R: Read + Send, S: StagingSink>(
    source: R,
    sink: &mut S,
    key: &[u8; 32],
    binding: &crate::Binding,
    total: u64,
    digest: &[u8; 32],
    cancel: &std::sync::atomic::AtomicBool,
    owner: &str,
    limits: Limits,
) -> Result<Counts> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if cancel.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        binding.validate()?;
        crate::restore::validate_history_owner(owner)?;
        limits.protocol()?;
        sink.begin()?;
        let counts =
            crate::restore::decrypt_parse(source, key, binding, total, digest, cancel, |reader| {
                parse_into(reader, sink, owner, limits)
            })?;
        if cancel.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        sink.commit(&counts)?;
        Ok(counts)
    }))
    .unwrap_or(Err(Error::Rejected));
    if result.is_err() {
        sink.abort();
    }
    result
}
