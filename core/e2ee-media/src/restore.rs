/*
 * chrono-protocol
 * restore.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Authenticated archive to an invisible generation-bound staging transaction.
use crate::{
    archive::{self, ArchiveSink, Counts},
    Binding, Error, Purpose, Result,
};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};

/// begin binds account/generation/operation leases. commit must atomically
/// activate all rows or fail without active changes. abort is idempotent and
/// may remove only this operation's staging rows. No plaintext file is created.
pub trait StagingSink: ArchiveSink {
    fn begin(&mut self) -> Result<()>;
    fn commit(&mut self, counts: &Counts) -> Result<()>;
    fn abort(&mut self);
}

struct DigestInput<R> {
    source: R,
    hash: crate::sodium::Digest,
}
impl<R: Read> Read for DigestInput<R> {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        let n = self.source.read(bytes)?;
        // A Read that reports n > bytes.len() is broken; fail as an I/O error.
        let filled = bytes
            .get(..n)
            .ok_or_else(|| std::io::Error::other("read overran buffer"))?;
        self.hash
            .update(filled)
            .map_err(|_| std::io::Error::other("provider rejected"))?;
        Ok(n)
    }
}
struct CancelWriter<'a> {
    pipe: crate::stream_pipe::Writer<'a>,
    cancel: &'a AtomicBool,
}
impl Write for CancelWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(std::io::Error::other("cancelled"));
        }
        self.pipe.write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.pipe.flush()
    }
}

/// Runs synchronous callbacks on the caller's worker. Crypto uses one scoped
/// worker and an OS-bounded pipe. Sink failure closes the pipe before joining,
/// preventing a blocked producer. commit follows FINAL, EOF, SHA and schema.
/// Cancellation is cooperative between IO calls; it cannot interrupt an OS IO.
pub fn restore_stream<R: Read + Send, S: StagingSink>(
    source: R,
    sink: &mut S,
    key: &[u8; 32],
    binding: &Binding,
    total: u64,
    digest: &[u8; 32],
    cancel: &AtomicBool,
) -> Result<Counts> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if cancel.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        binding.validate()?;
        sink.begin()?;
        let counts = decrypt_parse(source, key, binding, total, digest, cancel, |reader| {
            archive::parse_into(reader, sink)
        })?;
        sink.commit(&counts)?;
        Ok(counts)
    }))
    .unwrap_or(Err(Error::Rejected));
    if result.is_err() {
        sink.abort();
    }
    result
}

/// Common outer archive authentication. Parsing runs on the caller worker.
#[allow(clippy::too_many_arguments)]
pub(crate) fn decrypt_parse<R: Read + Send, C>(
    source: R,
    key: &[u8; 32],
    binding: &Binding,
    total: u64,
    digest: &[u8; 32],
    cancel: &AtomicBool,
    parse: impl FnOnce(UnixStream) -> Result<C>,
) -> Result<C> {
    let (reader, writer) = crate::stream_pipe::pair()?;
    let broken_pipe = AtomicBool::new(false);
    let (parsed, decoded) = std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let mut source = DigestInput {
                source,
                hash: crate::sodium::Digest::new()?,
            };
            crate::open(
                &mut source,
                CancelWriter {
                    pipe: crate::stream_pipe::Writer {
                        pipe: writer,
                        broken_pipe: &broken_pipe,
                    },
                    cancel,
                },
                key,
                binding,
                Purpose::Archive,
                total,
            )?;
            if !crate::sodium::digest_equal(&source.hash.finish()?, digest) {
                return Err(Error::Rejected);
            }
            Ok(())
        });
        let parsed = parse(reader);
        let decoded = worker.join().unwrap_or(Err(Error::Rejected));
        (parsed, decoded)
    });
    if cancel.load(Ordering::Acquire) {
        return Err(Error::Cancelled);
    }
    crate::stream_pipe::finish(decoded, parsed, broken_pipe.load(Ordering::Relaxed))
}

pub trait HistoryStagingSink: crate::history_archive::HistorySink {
    fn begin(&mut self) -> Result<()>;
    fn commit(&mut self, counts: &crate::history_archive::Counts) -> Result<()>;
    fn abort(&mut self);
}
/// STHIST05 only. Roster callbacks share the same invisible transaction and
/// cannot publish a send-authorized conversation independently of history.
#[allow(clippy::too_many_arguments)]
pub fn restore_roster_history_stream<
    R: Read + Send,
    S: HistoryStagingSink + crate::history_roster_archive::HistorySink,
>(
    source: R,
    sink: &mut S,
    key: &[u8; 32],
    binding: &Binding,
    total: u64,
    digest: &[u8; 32],
    cancel: &AtomicBool,
    owner: &str,
) -> Result<crate::history_roster_archive::Counts> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if cancel.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        binding.validate()?;
        validate_history_owner(owner)?;
        sink.begin()?;
        let counts = decrypt_parse(source, key, binding, total, digest, cancel, |reader| {
            crate::history_roster_archive::parse_into(reader, sink, owner)
        })?;
        sink.commit(&counts.history)?;
        Ok(counts)
    }))
    .unwrap_or(Err(Error::Rejected));
    if result.is_err() {
        sink.abort();
    }
    result
}
pub(crate) fn validate_history_owner(owner: &str) -> Result<()> {
    if owner.is_empty()
        || owner.len() > 128
        || !owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
    {
        return Err(Error::Input);
    }
    Ok(())
}
/// STHIST04 only, including unchanged authenticated remote ciphertext and
/// local draft data. Must target an invisible fresh-device generation.
#[allow(clippy::too_many_arguments)]
pub fn restore_history_stream<R: Read + Send, S: HistoryStagingSink>(
    source: R,
    sink: &mut S,
    key: &[u8; 32],
    binding: &Binding,
    total: u64,
    digest: &[u8; 32],
    cancel: &AtomicBool,
    owner: &str,
) -> Result<crate::history_archive::Counts> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if cancel.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        binding.validate()?;
        validate_history_owner(owner)?;
        sink.begin()?;
        let counts = decrypt_parse(source, key, binding, total, digest, cancel, |reader| {
            crate::history_archive::parse_into(reader, sink, owner)
        })?;
        sink.commit(&counts)?;
        Ok(counts)
    }))
    .unwrap_or(Err(Error::Rejected));
    if result.is_err() {
        sink.abort();
    }
    result
}
