/*
 * chrono-protocol
 * prepared_archive.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Verify a product wrapper in place: no plaintext file, DB write, or copy of
//! the multi-GiB ciphertext. The public header is compared, never trusted alone.
use crate::{
    archive::Presence,
    history_archive::{Counts, FileReference, HistoryMessage, HistorySink},
    history_roster_archive::{self, HistoryConversation},
    restore::HistoryStagingSink,
    Binding, Error, Result, ARCHIVE_LIMIT,
};
use std::{
    io::Read,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
const WRAPPER_BYTES: u64 = 125;
struct Discard<'a> {
    flag: &'a AtomicBool,
    probe: &'a dyn Fn() -> bool,
}
impl Discard<'_> {
    fn poll(&self) -> Result<()> {
        if self.flag.load(Ordering::Acquire) || (self.probe)() {
            self.flag.store(true, Ordering::Release);
            return Err(Error::Cancelled);
        }
        Ok(())
    }
}
impl HistorySink for Discard<'_> {
    fn message(&mut self, _: &HistoryMessage) -> Result<()> {
        self.poll()
    }
    fn file_begin(&mut self, _: &FileReference, _: Presence, _: u64) -> Result<()> {
        self.poll()
    }
    fn file_chunk(&mut self, _: &[u8]) -> Result<()> {
        self.poll()
    }
    fn file_end(&mut self) -> Result<()> {
        self.poll()
    }
}
impl HistoryStagingSink for Discard<'_> {
    fn begin(&mut self) -> Result<()> {
        self.poll()
    }
    fn commit(&mut self, _: &Counts) -> Result<()> {
        self.poll()
    }
    fn abort(&mut self) {}
}
impl history_roster_archive::HistorySink for Discard<'_> {
    fn conversation(&mut self, _: &HistoryConversation) -> Result<()> {
        self.poll()
    }
}
pub fn cipher_length(total: u64) -> Result<u64> {
    if total > ARCHIVE_LIMIT {
        return Err(Error::Input);
    }
    let chunks = total.checked_add(1_048_575).ok_or(Error::Input)? / 1_048_576;
    total
        .checked_add(44)
        .and_then(|n| n.checked_add(21 * chunks.max(1)))
        .ok_or(Error::Input)
}
#[allow(clippy::too_many_arguments)]
pub fn verify(
    input: &Path,
    key: &[u8; 32],
    binding: &Binding,
    total: u64,
    digest: &[u8; 32],
    owner: &str,
    flag: &AtomicBool,
    should_cancel: &dyn Fn() -> bool,
) -> Result<history_roster_archive::Counts> {
    binding.validate()?;
    if owner.len() != 32
        || !owner
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    {
        return Err(Error::Input);
    }
    for index in 0..16 {
        let byte =
            u8::from_str_radix(&owner[index * 2..index * 2 + 2], 16).map_err(|_| Error::Input)?;
        if byte != binding.0[index + 1] {
            return Err(Error::Rejected);
        }
    }
    let mut sink = Discard {
        flag,
        probe: should_cancel,
    };
    sink.poll()?;
    let length = cipher_length(total)?;
    let mut source = crate::files::open_input(input)?;
    if source.metadata()?.len() != length.checked_add(WRAPPER_BYTES).ok_or(Error::Input)? {
        return Err(Error::Rejected);
    }
    let mut header = [0u8; 125];
    source.read_exact(&mut header)?;
    if &header[..8] != b"STBKUP01"
        || header[8..12] != [1, 5, binding.0[0], 0]
        || header[12..77] != binding.0
        || header[77..85] != total.to_be_bytes()
        || header[85..93] != length.to_be_bytes()
        || header[93..125] != *digest
    {
        return Err(Error::Rejected);
    }
    // File is already positioned immediately after the strict fixed header.
    // Existing parser/secretstream enforce FINAL, EOF, SHA and all schema links.
    crate::restore::restore_roster_history_stream(
        source, &mut sink, key, binding, total, digest, flag, owner,
    )
}
