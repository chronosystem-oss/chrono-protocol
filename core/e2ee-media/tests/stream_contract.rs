/*
 * chrono-protocol
 * stream_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_media::{
    archive_key, open, random, seal, transform_file, Binding, Error, Purpose, CHUNK,
};
use std::io::{Cursor, Read, Write};
use std::path::PathBuf;
fn binding() -> Binding {
    Binding([1; 65])
}
fn encode(bytes: &[u8], purpose: Purpose) -> Vec<u8> {
    let mut cipher = Vec::new();
    seal(
        bytes,
        &mut cipher,
        &[7; 32],
        &binding(),
        purpose,
        bytes.len() as u64,
    )
    .unwrap();
    cipher
}
fn reject(cipher: &[u8], size: u64) -> bool {
    open(
        cipher,
        std::io::sink(),
        &[7; 32],
        &binding(),
        Purpose::Media,
        size,
    )
    .is_err()
}

#[test]
fn empty_has_authenticated_final() {
    let cipher = encode(&[], Purpose::Media);
    assert_eq!(cipher.len(), 65);
    assert!(!reject(&cipher, 0));
}
#[test]
fn sizes_at_chunk_boundaries_roundtrip() {
    for size in [1, CHUNK - 1, CHUNK, CHUNK + 1, CHUNK * 3 + 17] {
        let plain = vec![45; size];
        let cipher = encode(&plain, Purpose::Media);
        let mut decoded = Vec::new();
        open(
            cipher.as_slice(),
            &mut decoded,
            &[7; 32],
            &binding(),
            Purpose::Media,
            size as u64,
        )
        .unwrap();
        assert_eq!(plain, decoded);
    }
}
#[test]
fn same_input_never_reuses_sdk_header() {
    assert_ne!(
        encode(b"dummy", Purpose::Media),
        encode(b"dummy", Purpose::Media)
    );
}
#[test]
fn wrong_key_rejected() {
    assert!(open(
        encode(b"dummy", Purpose::Media).as_slice(),
        std::io::sink(),
        &[8; 32],
        &binding(),
        Purpose::Media,
        5
    )
    .is_err());
}
#[test]
fn all_binding_components_authenticated() {
    let cipher = encode(b"dummy", Purpose::Media);
    for offset in [0, 1, 17, 33, 49] {
        let mut other = binding();
        other.0[offset] = 2;
        assert!(open(
            cipher.as_slice(),
            std::io::sink(),
            &[7; 32],
            &other,
            Purpose::Media,
            5
        )
        .is_err());
    }
}

#[test]
fn environment_matches_common_dev_staging_production_contract() {
    for environment in [1, 2, 3] {
        let mut context = binding();
        context.0[0] = environment;
        let mut cipher = Vec::new();
        seal(
            b"dummy".as_slice(),
            &mut cipher,
            &[7; 32],
            &context,
            Purpose::Media,
            5,
        )
        .unwrap();
        open(
            cipher.as_slice(),
            std::io::sink(),
            &[7; 32],
            &context,
            Purpose::Media,
            5,
        )
        .unwrap();
    }
    for environment in [0, 4] {
        let mut context = binding();
        context.0[0] = environment;
        assert_eq!(
            seal(
                b"dummy".as_slice(),
                std::io::sink(),
                &[7; 32],
                &context,
                Purpose::Media,
                5
            ),
            Err(Error::Input)
        );
    }
}
#[test]
fn purpose_cannot_be_substituted() {
    let mut cipher = encode(b"dummy", Purpose::Media);
    cipher[..8].copy_from_slice(b"STARCHV1");
    assert!(open(
        cipher.as_slice(),
        std::io::sink(),
        &[7; 32],
        &binding(),
        Purpose::Archive,
        5
    )
    .is_err());
}
#[test]
fn expected_size_is_authoritative() {
    assert!(reject(&encode(b"dummy", Purpose::Media), 4));
}
#[test]
fn every_truncated_position_rejected() {
    let cipher = encode(b"dummy", Purpose::Media);
    for position in 0..cipher.len() {
        assert_eq!(
            open(
                &cipher[..position],
                std::io::sink(),
                &[7; 32],
                &binding(),
                Purpose::Media,
                5
            ),
            Err(Error::Rejected)
        );
    }
}
#[test]
fn trailing_data_rejected() {
    let mut cipher = encode(b"dummy", Purpose::Media);
    cipher.push(0);
    assert!(reject(&cipher, 5));
}
#[test]
fn every_cipher_byte_tamper_rejected() {
    let cipher = encode(b"dummy", Purpose::Media);
    for position in 0..cipher.len() {
        let mut corrupt = cipher.clone();
        corrupt[position] ^= 1;
        assert!(reject(&corrupt, 5));
    }
}
#[test]
fn record_reorder_duplicate_and_removal_rejected() {
    let cipher = encode(&vec![45; CHUNK * 2 + 5], Purpose::Media);
    let end1 = 44 + 4 + CHUNK + 17;
    let end2 = end1 + 4 + CHUNK + 17;
    for mutated in [
        [
            &cipher[..44],
            &cipher[end1..end2],
            &cipher[44..end1],
            &cipher[end2..],
        ]
        .concat(),
        [&cipher[..end1], &cipher[44..end1], &cipher[end1..]].concat(),
        [&cipher[..end1], &cipher[end2..]].concat(),
    ] {
        assert!(reject(&mutated, (CHUNK * 2 + 5) as u64));
    }
}
#[test]
fn oversized_record_rejected_before_allocation() {
    let mut cipher = encode(b"dummy", Purpose::Media);
    cipher[44..48].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(reject(&cipher, 5));
}
#[test]
fn source_length_mismatch_rejected() {
    assert!(seal(
        b"dummy".as_slice(),
        std::io::sink(),
        &[7; 32],
        &binding(),
        Purpose::Media,
        4
    )
    .is_err());
    assert!(seal(
        b"dummy".as_slice(),
        std::io::sink(),
        &[7; 32],
        &binding(),
        Purpose::Media,
        6
    )
    .is_err());
}
#[test]
fn declared_limit_rejected_without_read() {
    assert_eq!(
        seal(
            std::io::empty(),
            std::io::sink(),
            &[7; 32],
            &binding(),
            Purpose::Media,
            10 * 1024 * 1024 + 1
        ),
        Err(Error::Input)
    );
}
#[test]
fn sdk_archive_kdf_is_stable_and_key_separated() {
    let first = archive_key(&[7; 32]).unwrap();
    assert_ne!(first, [7; 32]);
    assert_eq!(first, archive_key(&[7; 32]).unwrap());
    assert_ne!(first, archive_key(&[8; 32]).unwrap());
}

struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let mut id = [0; 16];
        random(&mut id).unwrap();
        let path = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "safetap-media-{}",
            id.iter().map(|v| format!("{v:02x}")).collect::<String>()
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn p(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn atomic_publish_and_no_replace() {
    let d = Dir::new();
    std::fs::write(d.p("in"), b"dummy").unwrap();
    transform_file(
        &d.p("in"),
        &d.p("cipher"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        5,
        false,
    )
    .unwrap();
    transform_file(
        &d.p("cipher"),
        &d.p("out"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        5,
        true,
    )
    .unwrap();
    assert_eq!(std::fs::read(d.p("out")).unwrap(), b"dummy");
    assert_eq!(
        transform_file(
            &d.p("cipher"),
            &d.p("out"),
            &[7; 32],
            &binding(),
            Purpose::Media,
            5,
            true
        ),
        Err(Error::DestinationExists)
    );
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), 3);
}

#[test]
fn manifest_ciphertext_digest_is_checked_before_publication() {
    let d = Dir::new();
    std::fs::write(d.p("in"), b"dummy").unwrap();
    let digest = chrono_protocol_media::transform_file_verified(
        &d.p("in"),
        &d.p("cipher"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        5,
        false,
        None,
    )
    .unwrap();
    let mut wrong = digest;
    wrong[0] ^= 1;
    assert_eq!(
        chrono_protocol_media::transform_file_verified(
            &d.p("cipher"),
            &d.p("out"),
            &[7; 32],
            &binding(),
            Purpose::Media,
            5,
            true,
            Some(&wrong)
        ),
        Err(Error::Rejected)
    );
    assert!(!d.p("out").exists());
    chrono_protocol_media::transform_file_verified(
        &d.p("cipher"),
        &d.p("out"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        5,
        true,
        Some(&digest),
    )
    .unwrap();
    assert_eq!(std::fs::read(d.p("out")).unwrap(), b"dummy");
}
#[test]
fn auth_failure_does_not_publish_or_leave_stage() {
    let d = Dir::new();
    let mut cipher = encode(&vec![45; CHUNK + 1], Purpose::Media);
    *cipher.last_mut().unwrap() ^= 1;
    std::fs::write(d.p("cipher"), cipher).unwrap();
    assert!(transform_file(
        &d.p("cipher"),
        &d.p("out"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        (CHUNK + 1) as u64,
        true
    )
    .is_err());
    assert!(!d.p("out").exists());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), 1);
}
#[test]
fn input_output_and_parent_symlinks_rejected() {
    let d = Dir::new();
    std::fs::write(d.p("in"), b"dummy").unwrap();
    std::os::unix::fs::symlink(d.p("in"), d.p("symlink")).unwrap();
    assert!(transform_file(
        &d.p("symlink"),
        &d.p("out"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        5,
        false
    )
    .is_err());
    assert!(transform_file(
        &d.p("in"),
        &d.p("symlink"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        5,
        false
    )
    .is_err());
    std::fs::create_dir(d.p("dir")).unwrap();
    std::os::unix::fs::symlink(d.p("dir"), d.p("alias")).unwrap();
    assert!(transform_file(
        &d.p("in"),
        &d.p("alias").join("out"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        5,
        false
    )
    .is_err());
    assert_eq!(std::fs::read(d.p("in")).unwrap(), b"dummy");
}

struct Pattern {
    remaining: u64,
    max_request: usize,
}
impl Read for Pattern {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        self.max_request = self.max_request.max(out.len());
        let n = self.remaining.min(out.len() as u64) as usize;
        out[..n].fill(45);
        self.remaining -= n as u64;
        Ok(n)
    }
}
struct CheckedSink {
    total: u64,
    max_write: usize,
}
impl Write for CheckedSink {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        assert!(bytes.iter().all(|b| *b == 45));
        self.total += bytes.len() as u64;
        self.max_write = self.max_write.max(bytes.len());
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
#[test]
fn large_archive_uses_bounded_io_and_temp_file_not_total_memory() {
    let d = Dir::new();
    let total = 128 * 1024 * 1024 + 17;
    let mut source = Pattern {
        remaining: total,
        max_request: 0,
    };
    let mut encrypted = std::fs::File::create(d.p("cipher")).unwrap();
    seal(
        &mut source,
        &mut encrypted,
        &[7; 32],
        &binding(),
        Purpose::Archive,
        total,
    )
    .unwrap();
    assert!(source.max_request <= CHUNK);
    let mut sink = CheckedSink {
        total: 0,
        max_write: 0,
    };
    open(
        std::fs::File::open(d.p("cipher")).unwrap(),
        &mut sink,
        &[7; 32],
        &binding(),
        Purpose::Archive,
        total,
    )
    .unwrap();
    assert_eq!(sink.total, total);
    assert!(sink.max_write <= CHUNK);
}
#[test]
fn fragmented_transport_read_is_supported() {
    struct Fragments(Cursor<Vec<u8>>);
    impl Read for Fragments {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            let n = out.len().min(3);
            self.0.read(&mut out[..n])
        }
    }
    let cipher = encode(b"dummy", Purpose::Media);
    open(
        Fragments(Cursor::new(cipher)),
        std::io::sink(),
        &[7; 32],
        &binding(),
        Purpose::Media,
        5,
    )
    .unwrap();
}

#[test]
fn genuine_read_failure_stays_io_instead_of_framing_rejection() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("public dummy read failure"))
        }
    }
    assert_eq!(
        open(
            Broken,
            std::io::sink(),
            &[7; 32],
            &binding(),
            Purpose::Media,
            5
        ),
        Err(Error::Io)
    );
}
#[test]
fn truncated_c_abi_cipher_is_status_two_without_published_plaintext() {
    use std::os::unix::ffi::OsStrExt;
    unsafe extern "C" {
        fn st_e2ee_media_transform(
            mode: u8,
            purpose: u8,
            key: *const u8,
            binding: *const u8,
            input: *const u8,
            input_len: usize,
            output: *const u8,
            output_len: usize,
            total: u64,
        ) -> i32;
    }
    let dir = Dir::new();
    let cipher = encode(b"dummy", Purpose::Media);
    for length in [0, 1, 43, 44, cipher.len() - 1] {
        std::fs::write(dir.p("cipher"), &cipher[..length]).unwrap();
        let input = dir.p("cipher");
        let output = dir.p("plain");
        let (input, output) = (input.as_os_str().as_bytes(), output.as_os_str().as_bytes());
        let status = unsafe {
            st_e2ee_media_transform(
                1,
                0,
                [7u8; 32].as_ptr(),
                binding().0.as_ptr(),
                input.as_ptr(),
                input.len(),
                output.as_ptr(),
                output.len(),
                5,
            )
        };
        assert_eq!(status, 2);
        assert!(!dir.p("plain").exists());
        assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
    }
}

#[test]
fn verified_file_digest_matches_libsodium_across_frame_boundaries() {
    for size in [0, CHUNK, CHUNK + 1, 4 * CHUNK + 1] {
        let d = Dir::new();
        let plain = vec![0x39; size];
        std::fs::write(d.p("in"), &plain).unwrap();
        let digest = chrono_protocol_media::transform_file_verified(
            &d.p("in"),
            &d.p("cipher"),
            &[7; 32],
            &binding(),
            Purpose::Media,
            size as u64,
            false,
            None,
        )
        .unwrap();
        let file = std::fs::File::open(d.p("cipher")).unwrap();
        assert_eq!(
            digest,
            chrono_protocol_media::ciphertext_digest(file).unwrap()
        );
        let opened = chrono_protocol_media::transform_file_verified(
            &d.p("cipher"),
            &d.p("out"),
            &[7; 32],
            &binding(),
            Purpose::Media,
            size as u64,
            true,
            Some(&digest),
        )
        .unwrap();
        assert_eq!(opened, digest);
        assert_eq!(std::fs::read(d.p("out")).unwrap(), plain);
    }
}

#[test]
fn large_file_cancellation_and_wrong_digest_leave_no_stage() {
    let d = Dir::new();
    let size = 4 * CHUNK;
    std::fs::write(d.p("in"), vec![0x39; size]).unwrap();
    let mut calls = 0;
    let result = chrono_protocol_media::transform_file_cancellable(
        &d.p("in"),
        &d.p("cipher"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        size as u64,
        false,
        None,
        &mut || {
            calls += 1;
            calls >= 6
        },
    );
    assert_eq!(result, Err(Error::Cancelled));
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), 1);
    let mut digest = chrono_protocol_media::transform_file_verified(
        &d.p("in"),
        &d.p("cipher"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        size as u64,
        false,
        None,
    )
    .unwrap();
    digest[0] ^= 1;
    let result = chrono_protocol_media::transform_file_verified(
        &d.p("cipher"),
        &d.p("out"),
        &[7; 32],
        &binding(),
        Purpose::Media,
        size as u64,
        true,
        Some(&digest),
    );
    assert_eq!(result, Err(Error::Rejected));
    assert!(!d.p("out").exists());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), 2);
}
