/*
 * chrono-protocol
 * prepared_archive_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

#[path = "support/sigpipe.rs"]
mod sigpipe;
use chrono_protocol_media::{
    history_archive::HistoryMessage,
    history_roster_archive::{Builder, HistoryConversation},
    prepared_archive, *,
};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};
static FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);
const OWNER: &str = "11111111111111111111111111111111";
struct Fixture {
    dir: PathBuf,
    file: PathBuf,
    key: [u8; 32],
    binding: Binding,
    digest: [u8; 32],
    total: u64,
    bytes: Vec<u8>,
}
impl Fixture {
    fn new() -> Self {
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "safetap-prepared-{}-{}-{}",
            std::process::id(),
            FIXTURE_ID.fetch_add(1, Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        let mut builder = Builder::new(Vec::new(), 1, 1, 0).unwrap();
        builder
            .conversation(&HistoryConversation {
                version: 1,
                thread_id: "old:123".into(),
                peer_user_id: None,
                connection_id: None,
                display_name: "Public dummy".into(),
                avatar_asset_reference: None,
                relationship: 0,
                archived_status: 4,
                created_at_utc_micros: None,
            })
            .unwrap();
        let mut value = HistoryMessage::default();
        value.version = 1;
        value.thread_id = "old:123".into();
        value.message_id = "message:456".into();
        value.sender_state = 1;
        value.sender_user_id = Some("peer".into());
        value.body = Some("public dummy".into());
        value.message_kind = 1;
        value.protection = 3;
        value.delivery = 1;
        builder.message(&value).unwrap();
        let plain = builder.finish().unwrap();
        let total = plain.len() as u64;
        let mut binding = Binding([0x33; 65]);
        binding.0[0] = 3;
        binding.0[1..17].fill(0x11);
        let key = [0x42; 32];
        let mut cipher = Vec::new();
        seal(
            plain.as_slice(),
            &mut cipher,
            &key,
            &binding,
            Purpose::Archive,
            total,
        )
        .unwrap();
        let digest = ciphertext_digest(cipher.as_slice()).unwrap();
        let mut bytes = b"STBKUP01".to_vec();
        bytes.extend_from_slice(&[1, 5, 3, 0]);
        bytes.extend_from_slice(&binding.0);
        bytes.extend_from_slice(&total.to_be_bytes());
        bytes.extend_from_slice(&(cipher.len() as u64).to_be_bytes());
        bytes.extend_from_slice(&digest);
        bytes.extend_from_slice(&cipher);
        let file = dir.join("private.safetapbackup");
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&file)
            .unwrap();
        out.write_all(&bytes).unwrap();
        out.sync_all().unwrap();
        Self {
            dir,
            file,
            key,
            binding,
            digest,
            total,
            bytes,
        }
    }
    fn verify(&self) -> Result<chrono_protocol_media::history_roster_archive::Counts> {
        prepared_archive::verify(
            &self.file,
            &self.key,
            &self.binding,
            self.total,
            &self.digest,
            OWNER,
            &AtomicBool::new(false),
            &|| false,
        )
    }
    fn replace(&self, bytes: &[u8]) {
        fs::write(&self.file, bytes).unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).unwrap();
    }
}
#[test]
fn valid_wrapper_has_no_output_or_database_side_effects() {
    let f = Fixture::new();
    let counts = f.verify().unwrap();
    assert_eq!(counts.conversations, 1);
    assert_eq!(counts.history.messages, 1);
    assert_eq!(fs::read_dir(&f.dir).unwrap().count(), 1);
    assert_eq!(fs::read(&f.file).unwrap(), f.bytes);
}
#[test]
fn changed_public_header_cannot_rebind_completed_artifact() {
    let f = Fixture::new();
    for index in [0, 8, 9, 10, 11, 12, 30, 77, 85, 93, 124] {
        let mut changed = f.bytes.clone();
        changed[index] ^= 1;
        f.replace(&changed);
        assert!(f.verify().is_err());
    }
    assert_eq!(fs::read_dir(&f.dir).unwrap().count(), 1);
}
#[test]
fn wrong_key_owner_and_protected_digest_reject() {
    let f = Fixture::new();
    let flag = AtomicBool::new(false);
    let probe = || false;
    assert!(prepared_archive::verify(
        &f.file,
        &[0x43; 32],
        &f.binding,
        f.total,
        &f.digest,
        OWNER,
        &flag,
        &probe
    )
    .is_err());
    assert!(prepared_archive::verify(
        &f.file,
        &f.key,
        &f.binding,
        f.total,
        &f.digest,
        "22222222222222222222222222222222",
        &flag,
        &probe
    )
    .is_err());
    let mut bad = f.digest;
    bad[0] ^= 1;
    assert!(prepared_archive::verify(
        &f.file, &f.key, &f.binding, f.total, &bad, OWNER, &flag, &probe
    )
    .is_err());
}
#[test]
fn truncated_extra_and_modified_cipher_reject_strict_eof() {
    let f = Fixture::new();
    for variant in 0..3 {
        let mut bytes = f.bytes.clone();
        match variant {
            0 => {
                bytes.pop();
            }
            1 => bytes.push(0),
            _ => {
                let last = bytes.len() - 1;
                bytes[last] ^= 1;
            }
        }
        f.replace(&bytes);
        assert!(f.verify().is_err());
    }
}
#[test]
fn cancellation_before_io_and_during_parse_is_never_verified() {
    if !sigpipe::child_case("cancellation_before_io_and_during_parse_is_never_verified") {
        return;
    }
    let f = Fixture::new();
    for cancel_at in [0, 2] {
        let calls = AtomicUsize::new(0);
        let flag = AtomicBool::new(false);
        let result = prepared_archive::verify(
            &f.file,
            &f.key,
            &f.binding,
            f.total,
            &f.digest,
            OWNER,
            &flag,
            &|| calls.fetch_add(1, Ordering::Relaxed) >= cancel_at,
        );
        assert!(matches!(result, Err(Error::Cancelled)));
    }
    assert_eq!(fs::read(&f.file).unwrap(), f.bytes);
}
#[test]
fn noncanonical_owner_limits_and_symlink_reject() {
    let f = Fixture::new();
    let flag = AtomicBool::new(false);
    assert!(prepared_archive::verify(
        &f.file,
        &f.key,
        &f.binding,
        f.total,
        &f.digest,
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        &flag,
        &|| false
    )
    .is_err());
    assert!(prepared_archive::cipher_length(ARCHIVE_LIMIT + 1).is_err());
    assert!(prepared_archive::cipher_length(u64::MAX).is_err());
    let link = f.dir.join("alias");
    std::os::unix::fs::symlink(&f.file, &link).unwrap();
    assert!(prepared_archive::verify(
        &link,
        &f.key,
        &f.binding,
        f.total,
        &f.digest,
        OWNER,
        &flag,
        &|| false
    )
    .is_err());
    assert_eq!(fs::read(&f.file).unwrap(), f.bytes);
}
unsafe extern "C" {
    fn st_e2ee_history05_verify_prepared(
        key: *const u8,
        binding: *const u8,
        input: *const u8,
        input_len: usize,
        total: u64,
        digest: *const u8,
        owner: *const u8,
        owner_len: usize,
        cancel: Option<extern "C" fn(*mut std::ffi::c_void) -> u8>,
        context: *mut std::ffi::c_void,
    ) -> i32;
}
extern "C" fn keep_going(_: *mut std::ffi::c_void) -> u8 {
    0
}
extern "C" fn cancel(_: *mut std::ffi::c_void) -> u8 {
    1
}
#[test]
fn ffi_fixed_ranges_and_cancellation_fail_closed() {
    use std::os::unix::ffi::OsStrExt;
    let f = Fixture::new();
    let path = f.file.as_os_str().as_bytes();
    let call = |key, owner_len, cancel| unsafe {
        st_e2ee_history05_verify_prepared(
            key,
            f.binding.0.as_ptr(),
            path.as_ptr(),
            path.len(),
            f.total,
            f.digest.as_ptr(),
            OWNER.as_ptr(),
            owner_len,
            cancel,
            std::ptr::null_mut(),
        )
    };
    assert_eq!(
        call(
            f.key.as_ptr(),
            32,
            Some(keep_going as extern "C" fn(_) -> _)
        ),
        0
    );
    assert_eq!(
        call(
            std::ptr::null(),
            32,
            Some(keep_going as extern "C" fn(_) -> _)
        ),
        1
    );
    assert_eq!(
        call(
            f.key.as_ptr(),
            31,
            Some(keep_going as extern "C" fn(_) -> _)
        ),
        1
    );
    assert_eq!(call(f.key.as_ptr(), 32, None), 1);
    assert_eq!(
        call(f.key.as_ptr(), 32, Some(cancel as extern "C" fn(_) -> _)),
        6
    );
}

#[test]
fn replacement_after_header_keeps_verified_descriptor() {
    let f = Fixture::new();
    let replacement = f.dir.join("replacement");
    fs::write(&replacement, b"untrusted replacement").unwrap();
    let calls = AtomicUsize::new(0);
    let result = prepared_archive::verify(
        &f.file,
        &f.key,
        &f.binding,
        f.total,
        &f.digest,
        OWNER,
        &AtomicBool::new(false),
        &|| {
            if calls.fetch_add(1, Ordering::Relaxed) == 1 {
                fs::rename(&replacement, &f.file).unwrap();
            }
            false
        },
    )
    .unwrap();
    assert_eq!(result.history.messages, 1);
    assert_eq!(fs::read(&f.file).unwrap(), b"untrusted replacement");
}
#[test]
fn directory_zero_context_and_unconfigured_environment_reject() {
    let f = Fixture::new();
    let flag = AtomicBool::new(false);
    assert!(prepared_archive::verify(
        &f.dir,
        &f.key,
        &f.binding,
        f.total,
        &f.digest,
        OWNER,
        &flag,
        &|| false
    )
    .is_err());
    for environment in [0, 4] {
        let mut binding = Binding(f.binding.0);
        binding.0[0] = environment;
        assert!(prepared_archive::verify(
            &f.file,
            &f.key,
            &binding,
            f.total,
            &f.digest,
            OWNER,
            &flag,
            &|| false
        )
        .is_err());
    }
    for start in [1, 17, 33, 49] {
        let mut binding = Binding(f.binding.0);
        binding.0[start..start + 16].fill(0);
        assert!(prepared_archive::verify(
            &f.file,
            &f.key,
            &binding,
            f.total,
            &f.digest,
            OWNER,
            &flag,
            &|| false
        )
        .is_err());
    }
    for index in [8, 9, 10, 11] {
        let mut bytes = f.bytes.clone();
        bytes[index] = 255;
        f.replace(&bytes);
        assert!(f.verify().is_err());
    }
}
