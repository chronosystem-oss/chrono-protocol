/*
 * chrono-protocol
 * stream_pipe.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Internal bounded streams must be safe in a foreign host with SIGPIPE default.
use std::{io, os::unix::net::UnixStream};

pub(crate) fn pair() -> io::Result<(UnixStream, UnixStream)> {
    #[cfg(test)]
    PAIR_ATTEMPTS.with(|count| count.set(count.get() + 1));
    let (reader, writer) = UnixStream::pair()?;
    #[cfg(target_vendor = "apple")]
    {
        // Configure before either endpoint can reach a worker. RAII closes both
        // endpoints on failure. Do not change the host's process-wide signals.
        suppress_sigpipe(&reader)?;
        suppress_sigpipe(&writer)?;
    }
    // Linux/Android's UnixStream writes already use MSG_NOSIGNAL.
    Ok((reader, writer))
}

#[cfg(target_vendor = "apple")]
fn suppress_sigpipe(stream: &UnixStream) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    let enabled: libc::c_int = 1;
    // SAFETY: the stream owns this live socket, and enabled has the exact
    // integer size expected by SO_NOSIGPIPE for the duration of this call.
    let status = unsafe {
        libc::setsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_NOSIGPIPE,
            std::ptr::from_ref(&enabled).cast(),
            std::mem::size_of_val(&enabled) as libc::socklen_t,
        )
    };
    if status == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/support/sigpipe.rs"]
mod sigpipe;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn closed_peer_returns_broken_pipe_in_both_directions() {
        if !super::sigpipe::child_case(
            "stream_pipe::tests::closed_peer_returns_broken_pipe_in_both_directions",
        ) {
            return;
        }
        for reverse in [false, true] {
            let (a, b) = pair().unwrap();
            let (mut writer, reader) = if reverse { (b, a) } else { (a, b) };
            drop(reader);
            assert_eq!(
                writer.write(b"dummy").unwrap_err().kind(),
                io::ErrorKind::BrokenPipe
            );
            // The SDK must preserve the host's signal policy.
            let old = unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
            assert_eq!(old, libc::SIG_DFL);
        }
    }

    #[test]
    fn parser_failure_releases_blocked_decryption_worker() {
        if !super::sigpipe::child_case(
            "stream_pipe::tests::parser_failure_releases_blocked_decryption_worker",
        ) {
            return;
        }
        let binding = crate::Binding([3; 65]);
        let plain = vec![0x44; 2 * crate::CHUNK];
        let mut cipher = Vec::new();
        crate::seal(
            plain.as_slice(),
            &mut cipher,
            &[7; 32],
            &binding,
            crate::Purpose::Archive,
            plain.len() as u64,
        )
        .unwrap();
        let digest = crate::ciphertext_digest(cipher.as_slice()).unwrap();
        let result = crate::restore::decrypt_parse(
            cipher.as_slice(),
            &[7; 32],
            &binding,
            plain.len() as u64,
            &digest,
            &std::sync::atomic::AtomicBool::new(false),
            |mut reader| {
                reader.read_exact(&mut [0; 1])?;
                // Drop while the worker is writing a chunk larger than the pipe.
                Err::<(), _>(crate::Error::Rejected)
            },
        );
        assert_eq!(result, Err(crate::Error::Rejected));
    }
}

/// Track only failures from the internal pipe writer, before IO errors lose
/// their kind in the public Error conversion. A source's EIO or BrokenPipe
/// must never be mistaken for a downstream parser closing its reader.
pub(crate) struct Writer<'a> {
    pub(crate) pipe: UnixStream,
    pub(crate) broken_pipe: &'a std::sync::atomic::AtomicBool,
}
impl Writer<'_> {
    fn record<T>(&self, result: io::Result<T>) -> io::Result<T> {
        if result
            .as_ref()
            .is_err_and(|error| error.kind() == io::ErrorKind::BrokenPipe)
        {
            self.broken_pipe
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        result
    }
}
impl io::Write for Writer<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let result = io::Write::write(&mut self.pipe, bytes);
        self.record(result)
    }
    fn flush(&mut self) -> io::Result<()> {
        let result = io::Write::flush(&mut self.pipe);
        self.record(result)
    }
}

/// Only a recorded pipe-write failure permits a downstream error to replace
/// upstream IO. Other upstream errors (including genuine read IO) win.
/// Read the flag after the producer has returned/joined; it is not a fence.
pub(crate) fn finish<T>(
    upstream: crate::Result<()>,
    downstream: crate::Result<T>,
    broken_pipe: bool,
) -> crate::Result<T> {
    match (upstream, downstream) {
        (Err(crate::Error::Io), Err(error)) if broken_pipe => Err(error),
        (Err(error), _) => Err(error),
        (Ok(()), result) => result,
    }
}

#[cfg(test)]
mod result_tests {
    use crate::Error;
    #[test]
    fn only_recorded_pipe_io_can_yield_to_downstream_failure() {
        let errors = [
            Error::Input,
            Error::Provider,
            Error::Rejected,
            Error::Io,
            Error::DestinationExists,
            Error::Cancelled,
        ];
        for broken in [false, true] {
            for upstream in errors {
                for downstream in errors {
                    let expected = if upstream == Error::Io && broken {
                        downstream
                    } else {
                        upstream
                    };
                    assert_eq!(
                        super::finish(Err(upstream), Err::<(), _>(downstream), broken),
                        Err(expected)
                    );
                }
                assert_eq!(super::finish(Err(upstream), Ok(()), broken), Err(upstream));
                assert_eq!(
                    super::finish(Ok(()), Err::<(), _>(upstream), broken),
                    Err(upstream)
                );
            }
            assert_eq!(super::finish(Ok(()), Ok(7), broken), Ok(7));
        }
    }
    #[test]
    fn writer_records_actual_broken_pipe_only() {
        use std::{
            io::Write,
            sync::atomic::{AtomicBool, Ordering},
        };
        let (mut reader, pipe) = super::pair().unwrap();
        let flag = AtomicBool::new(false);
        let mut writer = super::Writer {
            pipe,
            broken_pipe: &flag,
        };
        writer.write_all(b"x").unwrap();
        let mut byte = [0];
        std::io::Read::read_exact(&mut reader, &mut byte).unwrap();
        assert!(!flag.load(Ordering::Relaxed));
        drop(reader);
        assert_eq!(
            writer.write(b"x").unwrap_err().kind(),
            std::io::ErrorKind::BrokenPipe
        );
        assert!(flag.load(Ordering::Relaxed));
    }
}

#[cfg(test)]
std::thread_local! {static PAIR_ATTEMPTS:std::cell::Cell<usize>=const {std::cell::Cell::new(0)};}
#[cfg(test)]
mod export_entry_tests {
    use crate::*;
    struct NoSource;
    impl history_export::Source for NoSource {
        fn conversation(&mut self, _: u32) -> Result<history_roster_archive::HistoryConversation> {
            panic!("unexpected producer callback")
        }
        fn message(&mut self, _: u32) -> Result<history_archive::HistoryMessage> {
            panic!("unexpected producer callback")
        }
        fn file(&mut self, _: u32) -> Result<(history_archive::FileReference, archive::Presence)> {
            panic!("unexpected producer callback")
        }
        fn read_file(&mut self, _: u32, _: &mut [u8]) -> std::io::Result<usize> {
            panic!("unexpected file IO")
        }
    }
    impl history06_export::Source for NoSource {
        fn conversation(&mut self, _: u32) -> Result<history_roster_archive::HistoryConversation> {
            panic!("unexpected producer callback")
        }
        fn message(
            &mut self,
            _: u32,
        ) -> Result<chrono_protocol_codec::history06::History06Message> {
            panic!("unexpected producer callback")
        }
        fn file(
            &mut self,
            _: u32,
        ) -> Result<(history06_archive::FileReference, archive::Presence)> {
            panic!("unexpected producer callback")
        }
        fn read_file(&mut self, _: u32, _: &mut [u8]) -> std::io::Result<usize> {
            panic!("unexpected file IO")
        }
    }
    #[test]
    fn invalid05_and06_binding_create_no_pipe_or_worker() {
        super::PAIR_ATTEMPTS.with(|count| count.set(0));
        let layout = history_export::Layout {
            conversations: 1,
            messages: 1,
            files: 1,
        };
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let plan = history_export::Measurement::from_parts(20, [0; 32]).unwrap();
        assert!(matches!(
            history_export::seal_snapshot(
                &mut NoSource,
                Vec::new(),
                layout,
                "owner",
                &plan,
                &[7; 32],
                &Binding([0; 65]),
                &cancel
            ),
            Err(Error::Input)
        ));
        let plan06 = history06_export::Measurement::from_parts(36, [0; 32]).unwrap();
        assert!(matches!(
            history06_export::seal_snapshot(
                &mut NoSource,
                Vec::new(),
                layout,
                [1; 16],
                history06_archive::Limits {
                    original_bytes: 1024,
                    preview_bytes: 1024
                },
                "owner",
                &plan06,
                &[7; 32],
                &Binding([0; 65]),
                &cancel
            ),
            Err(Error::Input)
        ));
        super::PAIR_ATTEMPTS.with(|count| assert_eq!(count.get(), 0));
    }
}
