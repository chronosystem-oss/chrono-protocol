/*
 * chrono-protocol
 * history_roster_archive.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! STHIST05 adds a bounded archive-only roster; STHIST04 remains strict.
use crate::{archive::Presence, history_archive as history, Error, Result, SensitiveBuffer};
pub use chrono_protocol_codec::history_roster::{
    HistoryConversation, MAX_CONVERSATIONS, MAX_CONVERSATION_RECORD,
};
use prost::Message;
use std::{
    collections::HashSet,
    io::{Read, Write},
};
const MAGIC: &[u8; 8] = b"STHIST05";

struct StripHistoryHeader<W> {
    output: W,
    remaining: usize,
}
impl<W: Write> Write for StripHistoryHeader<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let skipped = self.remaining.min(bytes.len());
        self.remaining -= skipped;
        if skipped == bytes.len() {
            return Ok(skipped);
        }
        // skipped <= bytes.len() by min() above, so the split never fails.
        let (_, rest) = bytes
            .split_at_checked(skipped)
            .ok_or_else(|| std::io::Error::other("skip out of range"))?;
        Ok(skipped + self.output.write(rest)?)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.output.flush()
    }
}
pub struct Builder<W: Write> {
    output: Option<W>,
    inner: Option<history::Builder<StripHistoryHeader<W>>>,
    threads: HashSet<String>,
    conversations: u32,
    messages: u32,
    files: u32,
    failed: bool,
}
impl<W: Write> Builder<W> {
    pub fn new(mut output: W, conversations: u32, messages: u32, files: u32) -> Result<Self> {
        if conversations > MAX_CONVERSATIONS
            || messages > history::MAX_MESSAGES
            || files > history::MAX_FILES
        {
            return Err(Error::Input);
        }
        output.write_all(MAGIC)?;
        for count in [conversations, messages, files] {
            output.write_all(&count.to_be_bytes())?;
        }
        Ok(Self {
            output: Some(output),
            inner: None,
            threads: HashSet::new(),
            conversations,
            messages,
            files,
            failed: false,
        })
    }
    pub fn conversation(&mut self, value: &HistoryConversation) -> Result<()> {
        if self.failed || self.inner.is_some() {
            self.failed = true;
            return Err(Error::Rejected);
        }
        self.failed = true;
        value.validate().map_err(|_| Error::Rejected)?;
        if self.threads.len() >= self.conversations as usize
            || !self.threads.insert(value.thread_id.clone())
        {
            return Err(Error::Rejected);
        }
        let encoded = SensitiveBuffer(value.encode_to_vec());
        let output = self.output.as_mut().ok_or(Error::Rejected)?;
        output.write_all(&[3])?;
        output.write_all(&(encoded.0.len() as u32).to_be_bytes())?;
        output.write_all(&encoded.0)?;
        self.failed = false;
        Ok(())
    }
    fn start(&mut self) -> Result<&mut history::Builder<StripHistoryHeader<W>>> {
        if self.failed || self.threads.len() != self.conversations as usize {
            self.failed = true;
            return Err(Error::Rejected);
        }
        if self.inner.is_none() {
            let output = self.output.take().ok_or(Error::Rejected)?;
            self.inner = Some(history::Builder::new(
                StripHistoryHeader {
                    output,
                    remaining: 16,
                },
                self.messages,
                self.files,
            )?);
        }
        self.inner.as_mut().ok_or(Error::Rejected)
    }
    pub fn message(&mut self, value: &history::HistoryMessage) -> Result<()> {
        if !self.threads.contains(&value.thread_id) {
            self.failed = true;
            return Err(Error::Rejected);
        }
        self.start()?.message(value)
    }
    pub fn file<R: Read>(
        &mut self,
        reference: &history::FileReference,
        presence: Presence,
        input: &mut R,
    ) -> Result<()> {
        self.start()?.file(reference, presence, input)
    }
    pub fn finish(mut self) -> Result<W> {
        self.start()?;
        let writer = self.inner.take().ok_or(Error::Rejected)?.finish()?;
        if writer.remaining != 0 {
            return Err(Error::Rejected);
        }
        Ok(writer.output)
    }
}

pub trait HistorySink: history::HistorySink {
    fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
        Err(Error::Input)
    }
}
struct LinkedSink<'a, S> {
    output: &'a mut S,
    threads: &'a HashSet<String>,
}
impl<S: HistorySink> history::HistorySink for LinkedSink<'_, S> {
    fn message(&mut self, message: &history::HistoryMessage) -> Result<()> {
        if !self.threads.contains(&message.thread_id) {
            return Err(Error::Rejected);
        }
        self.output.message(message)
    }
    fn file_begin(
        &mut self,
        reference: &history::FileReference,
        presence: Presence,
        length: u64,
    ) -> Result<()> {
        self.output.file_begin(reference, presence, length)
    }
    fn file_chunk(&mut self, bytes: &[u8]) -> Result<()> {
        self.output.file_chunk(bytes)
    }
    fn file_end(&mut self) -> Result<()> {
        self.output.file_end()
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Counts {
    pub conversations: u32,
    pub history: history::Counts,
}
pub struct Measurement {
    inner: history::Measurement,
    threads: HashSet<String>,
    conversations: u32,
    metadata_size: u64,
    started: bool,
    failed: bool,
}
impl Measurement {
    pub fn new(conversations: u32, messages: u32, files: u32) -> Result<Self> {
        if conversations > MAX_CONVERSATIONS {
            return Err(Error::Input);
        }
        Ok(Self {
            inner: history::Measurement::new(messages, files)?,
            threads: HashSet::new(),
            conversations,
            metadata_size: 4,
            started: false,
            failed: false,
        })
    }
    pub fn conversation(&mut self, value: &HistoryConversation) -> Result<()> {
        if self.failed || self.started {
            self.failed = true;
            return Err(Error::Rejected);
        }
        self.failed = true;
        value.validate().map_err(|_| Error::Rejected)?;
        if self.threads.len() >= self.conversations as usize
            || !self.threads.insert(value.thread_id.clone())
        {
            return Err(Error::Rejected);
        }
        self.metadata_size = self
            .metadata_size
            .checked_add(5 + value.encoded_len() as u64)
            .ok_or(Error::Input)?;
        self.failed = false;
        Ok(())
    }
    fn start(&mut self) -> Result<()> {
        if self.failed || self.threads.len() != self.conversations as usize {
            self.failed = true;
            return Err(Error::Rejected);
        }
        self.started = true;
        Ok(())
    }
    pub fn message(&mut self, value: &history::HistoryMessage) -> Result<()> {
        self.start()?;
        if !self.threads.contains(&value.thread_id) {
            self.failed = true;
            return Err(Error::Rejected);
        }
        self.inner.message(value)
    }
    pub fn file(&mut self, reference: &history::FileReference, presence: Presence) -> Result<()> {
        self.start()?;
        self.inner.file(reference, presence)
    }
    pub fn finish(mut self) -> Result<u64> {
        self.start()?;
        self.inner
            .finish()?
            .checked_add(self.metadata_size)
            .filter(|v| *v <= crate::ARCHIVE_LIMIT)
            .ok_or(Error::Input)
    }
}
fn read<const N: usize, R: Read>(input: &mut R) -> Result<[u8; N]> {
    let mut data = [0; N];
    input.read_exact(&mut data)?;
    Ok(data)
}
pub fn parse_into<R: Read, S: HistorySink>(
    mut input: R,
    output: &mut S,
    verified_owner: &str,
) -> Result<Counts> {
    if &read::<8, _>(&mut input)? != MAGIC {
        return Err(Error::Rejected);
    }
    let conversations = u32::from_be_bytes(read(&mut input)?);
    let messages = u32::from_be_bytes(read(&mut input)?);
    let files = u32::from_be_bytes(read(&mut input)?);
    if conversations > MAX_CONVERSATIONS
        || messages > history::MAX_MESSAGES
        || files > history::MAX_FILES
    {
        return Err(Error::Rejected);
    }
    let mut threads = HashSet::new();
    for _ in 0..conversations {
        if read::<1, _>(&mut input)? != [3] {
            return Err(Error::Rejected);
        }
        let length = u32::from_be_bytes(read(&mut input)?) as usize;
        if length == 0 || length > MAX_CONVERSATION_RECORD {
            return Err(Error::Rejected);
        }
        let mut bytes = SensitiveBuffer(vec![0; length]);
        input.read_exact(&mut bytes.0)?;
        let conversation =
            HistoryConversation::decode_canonical(&bytes.0).map_err(|_| Error::Rejected)?;
        if !threads.insert(conversation.thread_id.clone()) {
            return Err(Error::Rejected);
        }
        output.conversation(&conversation)?;
    }
    let mut header = b"STHIST04".to_vec();
    header.extend_from_slice(&messages.to_be_bytes());
    header.extend_from_slice(&files.to_be_bytes());
    let history = history::parse_into(
        std::io::Cursor::new(header).chain(input),
        &mut LinkedSink {
            output,
            threads: &threads,
        },
        verified_owner,
    )?;
    Ok(Counts {
        conversations,
        history,
    })
}
