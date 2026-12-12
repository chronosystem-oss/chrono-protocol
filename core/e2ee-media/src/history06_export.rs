/*
 * chrono-protocol
 * history06_export.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/27.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Export only from a confirmed encrypted metadata snapshot and immutable file
//! leases. Live DB reads and public output publication are outside this contract.
use crate::{
    archive::Presence,
    history06_archive::{self as roster, FileReference, Limits},
    history_export::Layout,
    history_roster_archive::HistoryConversation,
    Binding, Error, Purpose, Result, SensitiveBuffer,
};
use chrono_protocol_codec::history06::History06Message;
use prost::Message;
use std::{
    io::{Read, Write},
    sync::atomic::{AtomicBool, Ordering},
};
pub trait Source {
    fn conversation(&mut self, index: u32) -> Result<HistoryConversation>;
    fn message(&mut self, index: u32) -> Result<History06Message>;
    fn file(&mut self, index: u32) -> Result<(FileReference, Presence)>;
    fn read_file(&mut self, index: u32, output: &mut [u8]) -> std::io::Result<usize>;
}
pub struct Measurement {
    pub plaintext_length: u64,
    metadata_digest: [u8; 32],
}
impl Measurement {
    pub(crate) fn from_parts(plaintext_length: u64, metadata_digest: [u8; 32]) -> Result<Self> {
        if !(36..=crate::ARCHIVE_LIMIT).contains(&plaintext_length) {
            return Err(Error::Input);
        }
        Ok(Self {
            plaintext_length,
            metadata_digest,
        })
    }
    pub(crate) fn metadata_digest(&self) -> [u8; 32] {
        self.metadata_digest
    }
}
impl Drop for Measurement {
    fn drop(&mut self) {
        crate::sodium::wipe(&mut self.metadata_digest);
    }
}
struct MetadataHash(crate::sodium::Digest);
impl MetadataHash {
    fn new(layout: Layout, archive_id: [u8; 16], limits: Limits) -> Result<Self> {
        let mut hash = Self(crate::sodium::Digest::new()?);
        hash.write_all(b"SafeTap-STHIST06-snapshot-metadata-v1")?;
        for count in [layout.conversations, layout.messages, layout.files] {
            hash.write_all(&count.to_be_bytes())?;
        }
        hash.write_all(&archive_id)?;
        hash.write_all(&limits.original_bytes.to_be_bytes())?;
        hash.write_all(&limits.preview_bytes.to_be_bytes())?;
        Ok(hash)
    }
    fn record<M: Message>(&mut self, tag: u8, value: &M) -> Result<()> {
        let bytes = SensitiveBuffer(value.encode_to_vec());
        self.write_all(&[tag])?;
        self.write_all(&(bytes.0.len() as u32).to_be_bytes())?;
        self.write_all(&bytes.0)?;
        Ok(())
    }
}
impl Write for MetadataHash {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .update(bytes)
            .map_err(|_| std::io::Error::other("provider rejected"))?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn check(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        Err(Error::Cancelled)
    } else {
        Ok(())
    }
}
pub fn measure<S: Source>(
    source: &mut S,
    layout: Layout,
    archive_id: [u8; 16],
    limits: Limits,
    owner: &str,
    cancel: &AtomicBool,
) -> Result<Measurement> {
    check(cancel)?;
    let mut sizes = roster::Measurement::new(layout, archive_id, limits)?;
    let mut hash = MetadataHash::new(layout, archive_id, limits)?;
    for index in 0..layout.conversations {
        check(cancel)?;
        let value = source.conversation(index)?;
        sizes.conversation(&value)?;
        hash.record(3, &value)?;
    }
    for index in 0..layout.messages {
        check(cancel)?;
        let value = source.message(index)?;
        value
            .validate_for_owner(owner, limits.protocol()?)
            .map_err(|_| Error::Rejected)?;
        sizes.message(&value)?;
        hash.record(1, &value)?;
    }
    for index in 0..layout.files {
        check(cancel)?;
        let (reference, presence) = source.file(index)?;
        sizes.file(&reference, presence)?;
        hash_file(&mut hash, &reference, presence)?;
    }
    check(cancel)?;
    Ok(Measurement {
        plaintext_length: sizes.finish()?,
        metadata_digest: hash.0.finish()?,
    })
}
struct CancelRead<'a, R> {
    input: R,
    cancel: &'a AtomicBool,
}
impl<R: Read> Read for CancelRead<'_, R> {
    fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(std::io::Error::other("cancelled"));
        }
        self.input.read(output)
    }
}
struct FileReader<'a, S> {
    source: &'a mut S,
    index: u32,
    cancel: &'a AtomicBool,
}
impl<S: Source> Read for FileReader<'_, S> {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(std::io::Error::other("cancelled"));
        }
        let maximum = bytes.len().min(8192);
        // maximum <= bytes.len() by min() above, so this get_mut never fails.
        let window = bytes
            .get_mut(..maximum)
            .ok_or_else(|| std::io::Error::other("read window out of range"))?;
        self.source.read_file(self.index, window)
    }
}
/// Ciphertext staging only. Caller must still synchronize and verify its
/// account/operation lease before no-replace publication.
#[allow(clippy::too_many_arguments)]
pub fn seal_snapshot<S: Source, W: Write + Send>(
    source: &mut S,
    output: W,
    layout: Layout,
    archive_id: [u8; 16],
    limits: Limits,
    owner: &str,
    measurement: &Measurement,
    key: &[u8; 32],
    binding: &Binding,
    cancel: &AtomicBool,
) -> Result<W> {
    check(cancel)?;
    binding.validate()?;
    let (reader, writer) = crate::stream_pipe::pair()?;
    let broken_pipe = AtomicBool::new(false);
    let writer = crate::stream_pipe::Writer {
        pipe: writer,
        broken_pipe: &broken_pipe,
    };
    let (produced, sealed) = std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            let mut output = output;
            crate::seal(
                CancelRead {
                    input: reader,
                    cancel,
                },
                &mut output,
                key,
                binding,
                Purpose::Archive,
                measurement.plaintext_length,
            )?;
            Ok(output)
        });
        let produced = (|| {
            let mut builder = roster::Builder::new(writer, layout, archive_id, limits)?;
            let mut hash = MetadataHash::new(layout, archive_id, limits)?;
            for index in 0..layout.conversations {
                check(cancel)?;
                let value = source.conversation(index)?;
                builder.conversation(&value)?;
                hash.record(3, &value)?;
            }
            for index in 0..layout.messages {
                check(cancel)?;
                let value = source.message(index)?;
                value
                    .validate_for_owner(owner, limits.protocol()?)
                    .map_err(|_| Error::Rejected)?;
                builder.message(&value)?;
                hash.record(1, &value)?;
            }
            for index in 0..layout.files {
                check(cancel)?;
                let (reference, presence) = source.file(index)?;
                hash_file(&mut hash, &reference, presence)?;
                builder.file(
                    &reference,
                    presence,
                    &mut FileReader {
                        source,
                        index,
                        cancel,
                    },
                )?;
            }
            builder.finish()?;
            if !crate::sodium::digest_equal(&hash.0.finish()?, &measurement.metadata_digest) {
                return Err(Error::Rejected);
            }
            Ok(())
        })();
        (produced, worker.join().unwrap_or(Err(Error::Rejected)))
    });
    check(cancel)?;
    crate::stream_pipe::finish(produced, sealed, broken_pipe.load(Ordering::Relaxed))
}

fn hash_file<W: Write>(out: &mut W, reference: &FileReference, presence: Presence) -> Result<()> {
    out.write_all(&[2])?;
    for field in [
        reference.thread_id.as_bytes(),
        reference.message_id.as_bytes(),
        &reference.reference,
    ] {
        if field.is_empty() || field.len() > 128 {
            return Err(Error::Rejected);
        }
        out.write_all(&[field.len() as u8])?;
        out.write_all(field)?;
    }
    out.write_all(&[reference.kind, presence as u8])?;
    Ok(())
}
