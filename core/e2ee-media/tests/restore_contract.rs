/*
 * chrono-protocol
 * restore_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

#[path = "support/sigpipe.rs"]
mod sigpipe;
use chrono_protocol_media::{
    archive::{self, ArchiveSink},
    restore::{restore_stream, StagingSink},
    *,
};
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Default)]
struct Sink {
    staged: usize,
    active: usize,
    aborted: usize,
    fail: bool,
}
impl ArchiveSink for Sink {
    fn message(&mut self, _: &archive::Message<'_>) -> Result<()> {
        self.staged += 1;
        if self.fail {
            return Err(Error::Io);
        }
        Ok(())
    }
}
impl StagingSink for Sink {
    fn begin(&mut self) -> Result<()> {
        Ok(())
    }
    fn commit(&mut self, _: &archive::Counts) -> Result<()> {
        self.active = self.staged;
        Ok(())
    }
    fn abort(&mut self) {
        self.staged = 0;
        self.aborted += 1;
    }
}
fn fixture() -> (Vec<u8>, u64, [u8; 32], Binding) {
    let mut b = archive::Builder::new(Vec::new(), 1, 0).unwrap();
    b.message(&archive::Message {
        thread: [1; 16],
        logical: [2; 16],
        utc_micros: 1,
        body: "dummy",
    })
    .unwrap();
    let plain = b.finish().unwrap();
    let total = plain.len() as u64;
    let mut binding = Binding([1; 65]);
    binding.0[0] = 3;
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &[9; 32],
        &binding,
        Purpose::Archive,
        total,
    )
    .unwrap();
    let digest = ciphertext_digest(cipher.as_slice()).unwrap();
    (cipher, total, digest, binding)
}
#[test]
fn final_digest_and_schema_precede_activation() {
    let (cipher, total, digest, binding) = fixture();
    let mut sink = Sink::default();
    restore_stream(
        cipher.as_slice(),
        &mut sink,
        &[9; 32],
        &binding,
        total,
        &digest,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!((sink.active, sink.aborted), (1, 0));
}
#[test]
fn bad_digest_or_final_never_activates_and_aborts_staging() {
    let (mut cipher, total, digest, binding) = fixture();
    for bad_final in [false, true] {
        let mut expected = digest;
        if bad_final {
            let n = cipher.len();
            cipher[n - 1] ^= 1;
        } else {
            expected[0] ^= 1;
        }
        let mut sink = Sink::default();
        assert!(restore_stream(
            cipher.as_slice(),
            &mut sink,
            &[9; 32],
            &binding,
            total,
            &expected,
            &AtomicBool::new(false)
        )
        .is_err());
        assert_eq!((sink.active, sink.staged, sink.aborted), (0, 0, 1));
    }
}
#[test]
fn sink_failure_closes_pipe_and_aborts() {
    let (cipher, total, digest, binding) = fixture();
    let mut sink = Sink {
        fail: true,
        ..Default::default()
    };
    assert!(restore_stream(
        cipher.as_slice(),
        &mut sink,
        &[9; 32],
        &binding,
        total,
        &digest,
        &AtomicBool::new(false)
    )
    .is_err());
    assert_eq!((sink.active, sink.staged, sink.aborted), (0, 0, 1));
}
#[test]
fn cancellation_before_begin_does_not_activate() {
    let (cipher, total, digest, binding) = fixture();
    let mut sink = Sink::default();
    let flag = AtomicBool::new(false);
    flag.store(true, Ordering::Release);
    assert_eq!(
        restore_stream(
            cipher.as_slice(),
            &mut sink,
            &[9; 32],
            &binding,
            total,
            &digest,
            &flag
        ),
        Err(Error::Cancelled)
    );
    assert_eq!((sink.active, sink.aborted), (0, 1));
}

#[test]
fn commit_failure_leaves_active_unchanged_and_aborts() {
    struct FailCommit(Sink);
    impl ArchiveSink for FailCommit {
        fn message(&mut self, m: &archive::Message<'_>) -> Result<()> {
            self.0.message(m)
        }
    }
    impl StagingSink for FailCommit {
        fn begin(&mut self) -> Result<()> {
            Ok(())
        }
        fn commit(&mut self, _: &archive::Counts) -> Result<()> {
            Err(Error::Io)
        }
        fn abort(&mut self) {
            self.0.abort()
        }
    }
    let (cipher, total, digest, binding) = fixture();
    let mut sink = FailCommit(Sink::default());
    assert!(restore_stream(
        cipher.as_slice(),
        &mut sink,
        &[9; 32],
        &binding,
        total,
        &digest,
        &AtomicBool::new(false)
    )
    .is_err());
    assert_eq!((sink.0.active, sink.0.staged, sink.0.aborted), (0, 0, 1));
}
#[test]
fn cancellation_after_staged_message_still_aborts() {
    struct CancelSink<'a> {
        inner: Sink,
        flag: &'a AtomicBool,
    }
    impl ArchiveSink for CancelSink<'_> {
        fn message(&mut self, m: &archive::Message<'_>) -> Result<()> {
            self.inner.message(m)?;
            self.flag.store(true, Ordering::Release);
            Ok(())
        }
    }
    impl StagingSink for CancelSink<'_> {
        fn begin(&mut self) -> Result<()> {
            Ok(())
        }
        fn commit(&mut self, c: &archive::Counts) -> Result<()> {
            self.inner.commit(c)
        }
        fn abort(&mut self) {
            self.inner.abort()
        }
    }
    let (cipher, total, digest, binding) = fixture();
    let flag = AtomicBool::new(false);
    let mut sink = CancelSink {
        inner: Sink::default(),
        flag: &flag,
    };
    assert_eq!(
        restore_stream(
            cipher.as_slice(),
            &mut sink,
            &[9; 32],
            &binding,
            total,
            &digest,
            &flag
        ),
        Err(Error::Cancelled)
    );
    assert_eq!(
        (sink.inner.active, sink.inner.staged, sink.inner.aborted),
        (0, 0, 1)
    );
}
#[test]
fn valid_crypto_with_trailing_schema_data_aborts() {
    let (_, _, _, binding) = fixture();
    let mut builder = archive::Builder::new(Vec::new(), 1, 0).unwrap();
    builder
        .message(&archive::Message {
            thread: [1; 16],
            logical: [2; 16],
            utc_micros: 1,
            body: "dummy",
        })
        .unwrap();
    let mut plain = builder.finish().unwrap();
    plain.push(99);
    let total = plain.len() as u64;
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &[9; 32],
        &binding,
        Purpose::Archive,
        total,
    )
    .unwrap();
    let digest = ciphertext_digest(cipher.as_slice()).unwrap();
    let mut sink = Sink::default();
    assert!(restore_stream(
        cipher.as_slice(),
        &mut sink,
        &[9; 32],
        &binding,
        total,
        &digest,
        &AtomicBool::new(false)
    )
    .is_err());
    assert_eq!((sink.active, sink.staged, sink.aborted), (0, 0, 1));
}
#[test]
fn c_callback_borrowed_records_and_atomic_commit_contract() {
    if !sigpipe::child_case("c_callback_borrowed_records_and_atomic_commit_contract") {
        return;
    }
    use std::ffi::c_void;
    unsafe extern "C" {
        fn st_e2ee_archive_restore_staged(
            key: *const u8,
            binding: *const u8,
            input: *const u8,
            len: usize,
            total: u64,
            digest: *const u8,
            event: Option<extern "C" fn(u8, *const u8, usize, *mut c_void) -> i32>,
            cancel: Option<extern "C" fn(*mut c_void) -> u8>,
            context: *mut c_void,
        ) -> i32;
    }
    struct Context {
        events: Vec<u8>,
        valid: bool,
        response: i32,
    }
    extern "C" fn event(kind: u8, bytes: *const u8, len: usize, context: *mut c_void) -> i32 {
        // SAFETY: caller owns Context until synchronous native return; payload borrowed only here.
        let context = unsafe { &mut *context.cast::<Context>() };
        context.events.push(kind);
        if kind == 1 {
            if bytes.is_null() || len != 45 {
                context.valid = false;
                return 3;
            }
            let data = unsafe { std::slice::from_raw_parts(bytes, len) };
            context.valid &= &data[40..] == b"dummy";
            return context.response;
        }
        0
    }
    extern "C" fn cancel(_: *mut c_void) -> u8 {
        0
    }
    let (cipher, total, digest, binding) = fixture();
    let parent = std::env::temp_dir().canonicalize().unwrap();
    let dir = parent.join(format!(
        "chrono-protocol-media-restore-{}",
        std::process::id()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("cipher");
    for response in [0, 3, 6] {
        let mut input = cipher.clone();
        let mut input_total = total;
        if response != 0 {
            // Fail the first record while the worker is still writing a large chunk.
            let mut plain = Vec::new();
            open(
                input.as_slice(),
                &mut plain,
                &[9; 32],
                &binding,
                Purpose::Archive,
                total,
            )
            .unwrap();
            plain.resize(10 * CHUNK, 0x44);
            input_total = plain.len() as u64;
            input.clear();
            seal(
                plain.as_slice(),
                &mut input,
                &[9; 32],
                &binding,
                Purpose::Archive,
                input_total,
            )
            .unwrap();
        }
        let input_digest = if response == 0 {
            digest
        } else {
            ciphertext_digest(input.as_slice()).unwrap()
        };
        std::fs::write(&path, input).unwrap();
        let bytes = path.to_str().unwrap().as_bytes();
        let mut context = Context {
            events: Vec::new(),
            valid: true,
            response,
        };
        // SAFETY: all buffers and the exclusive context remain live through this synchronous call.
        let status = unsafe {
            st_e2ee_archive_restore_staged(
                [9u8; 32].as_ptr(),
                binding.0.as_ptr(),
                bytes.as_ptr(),
                bytes.len(),
                input_total,
                input_digest.as_ptr(),
                Some(event),
                Some(cancel),
                (&mut context as *mut Context).cast(),
            )
        };
        assert_eq!(status, response);
        assert!(context.valid);
        assert_eq!(
            context.events,
            vec![0, 1, if response == 0 { 5 } else { 6 }]
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn parser_failure_unblocks_large_crypto_producer_without_plaintext_file() {
    if !sigpipe::child_case("parser_failure_unblocks_large_crypto_producer_without_plaintext_file")
    {
        return;
    }
    let (_, _, _, binding) = fixture();
    let mut builder = archive::Builder::new(Vec::new(), 1, 0).unwrap();
    builder
        .message(&archive::Message {
            thread: [1; 16],
            logical: [2; 16],
            utc_micros: 1,
            body: "dummy",
        })
        .unwrap();
    let mut plain = builder.finish().unwrap();
    plain.resize(10 * CHUNK, 0x73);
    let total = plain.len() as u64;
    let mut cipher = Vec::new();
    seal(
        plain.as_slice(),
        &mut cipher,
        &[9; 32],
        &binding,
        Purpose::Archive,
        total,
    )
    .unwrap();
    let digest = ciphertext_digest(cipher.as_slice()).unwrap();
    let mut sink = Sink {
        fail: true,
        ..Default::default()
    };
    assert!(restore_stream(
        cipher.as_slice(),
        &mut sink,
        &[9; 32],
        &binding,
        total,
        &digest,
        &AtomicBool::new(false)
    )
    .is_err());
    assert_eq!((sink.active, sink.staged, sink.aborted), (0, 0, 1));
}

#[test]
fn schema_rejection_is_status_two_for_small_and_blocked_large_archives() {
    if !sigpipe::child_case("schema_rejection_is_status_two_for_small_and_blocked_large_archives") {
        return;
    }
    use std::{ffi::c_void, os::unix::ffi::OsStrExt};
    unsafe extern "C" {
        fn st_e2ee_archive_restore_staged(
            key: *const u8,
            binding: *const u8,
            input: *const u8,
            len: usize,
            total: u64,
            digest: *const u8,
            event: Option<extern "C" fn(u8, *const u8, usize, *mut c_void) -> i32>,
            cancel: Option<extern "C" fn(*mut c_void) -> u8>,
            context: *mut c_void,
        ) -> i32;
    }
    extern "C" fn event(kind: u8, _: *const u8, _: usize, context: *mut c_void) -> i32 {
        unsafe { &mut *context.cast::<Vec<u8>>() }.push(kind);
        0
    }
    extern "C" fn cancel(_: *mut c_void) -> u8 {
        0
    }
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let path = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("chrono-schema-rejection-{}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    let dir = Temp(path);
    let binding = Binding([3; 65]);
    for extra in [16, 2 * CHUNK] {
        let mut builder = archive::Builder::new(Vec::new(), 1, 0).unwrap();
        builder
            .message(&archive::Message {
                thread: [1; 16],
                logical: [2; 16],
                utc_micros: 1,
                body: "public dummy",
            })
            .unwrap();
        let mut plain = builder.finish().unwrap();
        plain.resize(plain.len() + extra, 0x44);
        let mut cipher = Vec::new();
        seal(
            plain.as_slice(),
            &mut cipher,
            &[9; 32],
            &binding,
            Purpose::Archive,
            plain.len() as u64,
        )
        .unwrap();
        let digest = ciphertext_digest(cipher.as_slice()).unwrap();
        let input = dir.0.join("input");
        std::fs::write(&input, cipher).unwrap();
        let input = input.as_os_str().as_bytes();
        let mut events = Vec::<u8>::new();
        let status = unsafe {
            st_e2ee_archive_restore_staged(
                [9u8; 32].as_ptr(),
                binding.0.as_ptr(),
                input.as_ptr(),
                input.len(),
                plain.len() as u64,
                digest.as_ptr(),
                Some(event),
                Some(cancel),
                (&mut events as *mut Vec<u8>).cast(),
            )
        };
        assert_eq!(status, 2);
        assert_eq!(events, vec![0, 1, 6]);
        assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
    }
}
