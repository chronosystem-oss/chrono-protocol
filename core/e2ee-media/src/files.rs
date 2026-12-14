/*
 * chrono-protocol
 * files.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Directory-FD anchored no-follow IO, private staging and no-replace publication.
use crate::{Binding, Error, Purpose, Result};
use sha2::{Digest, Sha256};
use std::ffi::CString;
use std::fs::File;
use std::io::Read;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path};

fn child(dir: &File, name: &CString, flags: i32, mode: u32) -> Result<File> {
    // SAFETY: live directory FD, nul-terminated basename and platform flags.
    let fd = unsafe {
        libc::openat(
            dir.as_raw_fd(),
            name.as_ptr(),
            flags | libc::O_CLOEXEC | libc::O_NOFOLLOW,
            mode as libc::c_uint,
        )
    };
    if fd < 0 {
        return Err(Error::Io);
    }
    // SAFETY: uniquely owned FD just returned by openat.
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn parent(path: &Path) -> Result<(File, CString)> {
    // The Android application's mount namespace may make this OS-owned
    // ancestor an alias even when adb shell sees a directory. Do not resolve
    // any caller-controlled child component or final file name.
    #[cfg(target_os = "android")]
    let android_path = {
        // SAFETY: geteuid has no pointer or lifetime preconditions.
        let user = unsafe { libc::geteuid() } / 100_000;
        let prefix = std::path::PathBuf::from(format!("/data/user/{user}"));
        if path.starts_with(&prefix) {
            let canonical = std::fs::canonicalize(&prefix)?;
            Some(android_user_path(path, &prefix, &canonical)?)
        } else {
            None
        }
    };
    #[cfg(target_os = "android")]
    let path = android_path.as_deref().unwrap_or(path);
    // Foundation can remove /private even after resolvingSymlinksInPath,
    // yielding /var/... on a real iPhone. Resolve only this OS-owned alias;
    // never canonicalize the whole caller path (which would follow children).
    #[cfg(target_os = "ios")]
    let apple_path = {
        if path.starts_with("/var") {
            Some(apple_var_path(path, &std::fs::canonicalize("/var")?)?)
        } else {
            None
        }
    };
    #[cfg(target_os = "ios")]
    let path = apple_path.as_deref().unwrap_or(path);
    if !path.is_absolute() {
        return Err(Error::Input);
    }
    let mut components = path.components();
    if components.next() != Some(Component::RootDir) {
        return Err(Error::Input);
    }
    let parts: Vec<_> = components.collect();
    if parts.is_empty() {
        return Err(Error::Input);
    }
    // iOS permits searching sandbox ancestors, but not opening those
    // directories for listing. Keep FD anchoring and no-follow semantics;
    // reopen only the final app-owned directory for readable/fsync access.
    #[cfg(target_os = "ios")]
    let mut dir = {
        let root = CString::new("/").map_err(|_| Error::Input)?;
        // SAFETY: fixed nul-terminated root path, search-only directory flags.
        let fd = unsafe {
            libc::open(
                root.as_ptr(),
                libc::O_SEARCH | libc::O_CLOEXEC | libc::O_NOFOLLOW,
            )
        };
        if fd < 0 {
            return Err(Error::Io);
        }
        // SAFETY: uniquely owned valid descriptor returned by open.
        unsafe { File::from_raw_fd(fd) }
    };
    #[cfg(target_os = "android")]
    let mut dir = {
        // App SELinux permits searching '/', not opening it for listing.
        // O_PATH retains directory-FD anchoring without requiring read access.
        let root = CString::new("/").map_err(|_| Error::Input)?;
        // SAFETY: fixed live C string; returned FD is owned exactly once below.
        let fd = unsafe {
            libc::open(
                root.as_ptr(),
                libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC | libc::O_NOFOLLOW,
            )
        };
        if fd < 0 {
            return Err(Error::Io);
        }
        // SAFETY: unique valid directory FD; used for openat, never read().
        unsafe { File::from_raw_fd(fd) }
    };
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let mut dir = File::open("/")?;
    for (index, part) in parts.iter().enumerate() {
        let Component::Normal(name) = part else {
            return Err(Error::Input);
        };
        let name = CString::new(name.as_bytes()).map_err(|_| Error::Input)?;
        if index == parts.len() - 1 {
            // Intermediate Android ancestors (/data) allow search but not directory listing.
            // Reopen only the final app-owned directory for sync_all after publish.
            let readable = child(
                &dir,
                &CString::new(".").map_err(|_| Error::Input)?,
                libc::O_RDONLY | libc::O_DIRECTORY,
                0,
            )?;
            return Ok((readable, name));
        }
        #[cfg(target_os = "android")]
        let flags = libc::O_PATH | libc::O_DIRECTORY;
        #[cfg(target_os = "ios")]
        let flags = libc::O_SEARCH;
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let flags = libc::O_RDONLY | libc::O_DIRECTORY;
        dir = child(&dir, &name, flags, 0)?;
    }
    Err(Error::Input)
}

#[cfg(any(test, target_os = "android"))]
fn android_user_path(path: &Path, prefix: &Path, canonical: &Path) -> Result<std::path::PathBuf> {
    let suffix = path.strip_prefix(prefix).map_err(|_| Error::Input)?;
    if canonical != prefix && canonical != Path::new("/data/data") {
        return Err(Error::Input);
    }
    Ok(canonical.join(suffix))
}

#[cfg(any(test, target_os = "ios"))]
fn apple_var_path(path: &Path, canonical_var: &Path) -> Result<std::path::PathBuf> {
    if canonical_var != Path::new("/private/var") {
        return Err(Error::Input);
    }
    let suffix = path.strip_prefix("/var").map_err(|_| Error::Input)?;
    Ok(canonical_var.join(suffix))
}

#[cfg(test)]
mod apple_alias_tests {
    use super::*;

    #[test]
    fn system_var_alias_only_keeps_untrusted_children_for_nofollow_walk() {
        assert_eq!(
            apple_var_path(
                Path::new("/var/mobile/owned/link/file"),
                Path::new("/private/var")
            )
            .unwrap(),
            Path::new("/private/var/mobile/owned/link/file")
        );
        assert!(apple_var_path(Path::new("/variable/file"), Path::new("/private/var")).is_err());
        assert!(
            apple_var_path(Path::new("/var/mobile/file"), Path::new("/unexpected/var")).is_err()
        );
    }
}

#[cfg(test)]
mod android_alias_tests {
    use super::*;
    #[test]
    fn current_user_os_alias_only() {
        assert_eq!(
            android_user_path(
                Path::new("/data/user/0/app/cache/file"),
                Path::new("/data/user/0"),
                Path::new("/data/data")
            )
            .unwrap(),
            Path::new("/data/data/app/cache/file")
        );
        assert_eq!(
            android_user_path(
                Path::new("/data/user/10/app/file"),
                Path::new("/data/user/10"),
                Path::new("/data/user/10")
            )
            .unwrap(),
            Path::new("/data/user/10/app/file")
        );
    }
    #[test]
    fn other_user_or_unexpected_target_rejected() {
        assert!(android_user_path(
            Path::new("/data/user/1/app/file"),
            Path::new("/data/user/0"),
            Path::new("/data/data")
        )
        .is_err());
        assert!(android_user_path(
            Path::new("/data/user/00/app/file"),
            Path::new("/data/user/0"),
            Path::new("/data/data")
        )
        .is_err());
        assert!(android_user_path(
            Path::new("/data/user/0/app/file"),
            Path::new("/data/user/0"),
            Path::new("/unexpected")
        )
        .is_err());
    }
    #[test]
    fn untrusted_children_not_resolved() {
        assert_eq!(
            android_user_path(
                Path::new("/data/user/0/app/link/file"),
                Path::new("/data/user/0"),
                Path::new("/data/data")
            )
            .unwrap(),
            Path::new("/data/data/app/link/file")
        );
    }
}

struct Stage {
    dir: File,
    name: CString,
    file: File,
}
impl Drop for Stage {
    fn drop(&mut self) {
        // SAFETY: owned directory and stage basename; unlink does not follow target symlinks.
        unsafe { libc::unlinkat(self.dir.as_raw_fd(), self.name.as_ptr(), 0) };
    }
}

fn make_stage(output: &Path) -> Result<(Stage, CString)> {
    let (out_dir, out_name) = parent(output)?;
    let mut random = [0; 16];
    crate::random(&mut random)?;
    let name = format!(
        ".st-e2ee-{}.partial",
        random
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let stage_name = CString::new(name).map_err(|_| Error::Input)?;
    let stage_file = child(
        &out_dir,
        &stage_name,
        libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL,
        0o600,
    )?;
    let stage = Stage {
        dir: out_dir,
        name: stage_name,
        file: stage_file,
    };
    Ok((stage, out_name))
}

/// Paths must belong to app-managed storage, never server-provided names. Input/output cannot alias.
/// Caller publishes DB cache row only after success; crash-orphan stage cleanup is a separate startup task.
pub fn transform_file(
    input: &Path,
    output: &Path,
    key: &[u8; 32],
    binding: &Binding,
    purpose: Purpose,
    expected: u64,
    decrypt: bool,
) -> Result<()> {
    // This entry point has no manifest digest input or output. Secretstream
    // authentication and the staging/publication checks still apply.
    transform(
        input,
        output,
        key,
        binding,
        purpose,
        expected,
        decrypt,
        DigestMode::Skip,
        &mut || false,
    )
    .map(|_| ())
}

/// When decrypting, expected ciphertext digest comes from the authenticated manifest.
/// Returned digest may be published with the immutable ciphertext only on successful seal.
#[allow(clippy::too_many_arguments)]
pub fn transform_file_verified(
    input: &Path,
    output: &Path,
    key: &[u8; 32],
    binding: &Binding,
    purpose: Purpose,
    expected: u64,
    decrypt: bool,
    expected_digest: Option<&[u8; 32]>,
) -> Result<[u8; 32]> {
    transform_file_cancellable(
        input,
        output,
        key,
        binding,
        purpose,
        expected,
        decrypt,
        expected_digest,
        &mut || false,
    )
}

/// Cancellation is checked before IO and before atomic publication. After publication success wins.
/// Callback runs synchronously on this worker, must not throw or recursively borrow native state.
#[allow(clippy::too_many_arguments)]
pub fn transform_file_cancellable(
    input: &Path,
    output: &Path,
    key: &[u8; 32],
    binding: &Binding,
    purpose: Purpose,
    expected: u64,
    decrypt: bool,
    expected_digest: Option<&[u8; 32]>,
    should_cancel: &mut dyn FnMut() -> bool,
) -> Result<[u8; 32]> {
    transform(
        input,
        output,
        key,
        binding,
        purpose,
        expected,
        decrypt,
        DigestMode::Compute(expected_digest),
        should_cancel,
    )?
    .ok_or(Error::Provider)
}

enum DigestMode<'a> {
    Skip,
    Compute(Option<&'a [u8; 32]>),
}

#[allow(clippy::too_many_arguments)]
fn transform(
    input: &Path,
    output: &Path,
    key: &[u8; 32],
    binding: &Binding,
    purpose: Purpose,
    expected: u64,
    decrypt: bool,
    mode: DigestMode<'_>,
    should_cancel: &mut dyn FnMut() -> bool,
) -> Result<Option<[u8; 32]>> {
    let cancel = crate::cancel::Check::new(should_cancel);
    cancel.check()?;
    let (in_dir, in_name) = parent(input)?;
    // Never wait for a FIFO writer before metadata can reject non-regular input.
    // O_NONBLOCK has no effect on regular file IO; O_NOFOLLOW remains enforced.
    let mut source = child(&in_dir, &in_name, libc::O_RDONLY | libc::O_NONBLOCK, 0)?;
    if !source.metadata()?.is_file() {
        return Err(Error::Input);
    }
    let (mut stage, out_name) = make_stage(output)?;
    let reader = crate::cancel::Reader {
        inner: &mut source,
        check: &cancel,
    };
    let writer = crate::cancel::Writer {
        inner: &mut stage.file,
        check: &cancel,
    };
    let mut digest = match mode {
        DigestMode::Skip => None,
        DigestMode::Compute(_) => Some(FileDigest::new(expected)),
    };
    let result = if decrypt {
        let input = DigestIo {
            inner: reader,
            digest: digest.as_mut(),
        };
        cancel.translate(crate::open(input, writer, key, binding, purpose, expected))
    } else {
        let output = DigestIo {
            inner: writer,
            digest: digest.as_mut(),
        };
        cancel.translate(crate::seal(reader, output, key, binding, purpose, expected))
    };
    let digest = digest.map(FileDigest::finish).transpose();
    result?;
    let digest = digest?;
    if decrypt {
        if let DigestMode::Compute(Some(wanted)) = mode {
            if !crate::sodium::digest_equal(digest.as_ref().ok_or(Error::Provider)?, wanted) {
                return Err(Error::Rejected);
            }
        }
    }
    cancel.check()?;
    stage.file.sync_all()?;
    cancel.check()?;
    publish_stage(&stage, &out_name)?;
    Ok(digest)
}

fn publish_stage(stage: &Stage, out_name: &CString) -> Result<()> {
    // SAFETY: same-directory FD anchored basenames. Both platform APIs atomically refuse replacement.
    #[cfg(target_os = "android")]
    let linked = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            stage.dir.as_raw_fd(),
            stage.name.as_ptr(),
            stage.dir.as_raw_fd(),
            out_name.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    #[cfg(not(target_os = "android"))]
    let linked = unsafe {
        libc::linkat(
            stage.dir.as_raw_fd(),
            stage.name.as_ptr(),
            stage.dir.as_raw_fd(),
            out_name.as_ptr(),
            0,
        )
    };
    if linked != 0 {
        return Err(
            if std::io::Error::last_os_error().raw_os_error() == Some(libc::EEXIST) {
                Error::DestinationExists
            } else {
                Error::Io
            },
        );
    }
    // If directory sync fails the result is uncertain: caller must not publish DB row or retry overwrite.
    stage.dir.sync_all()?;
    Ok(())
}

/// Produce ciphertext into an FD-anchored private stage. The final permit must
/// validate the caller's still-current operation/owner lease. No plaintext
/// archive or existing destination is ever replaced by this helper.
pub(crate) fn write_encrypted_output(
    output: &Path,
    produce: impl FnOnce(&mut File) -> Result<()>,
    should_cancel: &mut dyn FnMut() -> bool,
    final_permit: impl FnOnce() -> Result<()>,
) -> Result<[u8; 32]> {
    let cancel = crate::cancel::Check::new(should_cancel);
    cancel.check()?;
    let (mut stage, name) = make_stage(output)?;
    cancel.translate(produce(&mut stage.file))?;
    cancel.check()?;
    stage.file.sync_all()?;
    let mut reader = crate::cancel::Reader {
        inner: child(&stage.dir, &stage.name, libc::O_RDONLY, 0)?,
        check: &cancel,
    };
    let digest = cancel.translate(crate::ciphertext_digest(&mut reader))?;
    final_permit()?;
    cancel.check()?;
    publish_stage(&stage, &name)?;
    Ok(digest)
}

// Pipeline large ciphertext frames with the next secretstream operation.
// Only owned ciphertext crosses threads. Keep callbacks and file descriptors
// on the caller thread, and join even on rejection or cancellation.
enum FileDigest {
    Inline(Sha256),
    Worker(
        std::sync::mpsc::SyncSender<Vec<u8>>,
        std::thread::JoinHandle<[u8; 32]>,
    ),
}

impl FileDigest {
    fn new(size: u64) -> Self {
        if size >= 4 * crate::CHUNK as u64 {
            let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(1);
            if let Ok(handle) = std::thread::Builder::new().spawn(move || {
                let mut hash = Sha256::new();
                for bytes in rx {
                    hash.update(bytes);
                }
                hash.finalize().into()
            }) {
                return Self::Worker(tx, handle);
            }
        }
        Self::Inline(Sha256::new())
    }

    fn update(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        match self {
            Self::Inline(hash) => hash.update(bytes),
            Self::Worker(tx, _) => tx
                .send(bytes.to_vec())
                .map_err(|_| std::io::Error::other("digest worker stopped"))?,
        }
        Ok(())
    }

    fn finish(self) -> Result<[u8; 32]> {
        match self {
            Self::Inline(hash) => Ok(hash.finalize().into()),
            Self::Worker(tx, handle) => {
                drop(tx);
                handle.join().map_err(|_| Error::Provider)
            }
        }
    }
}

// Hash only ciphertext actually transferred, including framing and short writes.
struct DigestIo<'a, T> {
    inner: T,
    digest: Option<&'a mut FileDigest>,
}
impl<T> DigestIo<'_, T> {
    fn record(&mut self, bytes: &[u8], n: usize) -> std::io::Result<usize> {
        let transferred = bytes
            .get(..n)
            .ok_or_else(|| std::io::Error::other("invalid transfer length"))?;
        if let Some(digest) = &mut self.digest {
            digest.update(transferred)?;
        }
        Ok(n)
    }
}
impl<R: Read> Read for DigestIo<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(out)?;
        self.record(out, n)
    }
}
impl<W: std::io::Write> std::io::Write for DigestIo<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(bytes)?;
        self.record(bytes, n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

/// Opens an app-owned immutable ciphertext input without following any symlink.
pub(crate) fn open_input(input: &Path) -> Result<File> {
    let (dir, name) = parent(input)?;
    let file = child(&dir, &name, libc::O_RDONLY | libc::O_NONBLOCK, 0)?;
    if !file.metadata()?.is_file() {
        return Err(Error::Input);
    }
    Ok(file)
}

#[cfg(test)]
mod digest_tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn short_write_hashes_only_the_accepted_prefix() {
        let mut bytes = [0; 3];
        let mut hash = FileDigest::new(3);
        let mut writer = DigestIo {
            inner: &mut bytes[..],
            digest: Some(&mut hash),
        };
        assert_eq!(writer.write(b"abcdef").unwrap(), 3);
        assert_eq!(writer.write(b"def").unwrap(), 0);
        assert_eq!(
            hash.finish().unwrap(),
            <[u8; 32]>::from(Sha256::digest(b"abc"))
        );
    }
}
