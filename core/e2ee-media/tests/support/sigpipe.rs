/*
 * chrono-protocol
 * sigpipe.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Re-execute exactly one case with the signal disposition of a foreign ABI host.
use std::io::{Read, Seek, SeekFrom};
struct Output {
    file: std::fs::File,
    path: std::path::PathBuf,
}
impl Drop for Output {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
fn output() -> Output {
    use std::os::unix::fs::OpenOptionsExt;
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "chrono-sigpipe-{}-{}-{}.log",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .unwrap();
    Output { file, path }
}
pub fn child_case(name: &str) -> bool {
    const MARKER: &str = "CHRONO_SIGPIPE_CASE";
    if std::env::var(MARKER).as_deref() == Ok(name) {
        assert_ne!(
            unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) },
            libc::SIG_ERR
        );
        return true;
    }
    // A regular file avoids blocking a verbose child on a full stdout pipe.
    let mut captured = output();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        // Keep test output captured and use the parallel reporter even when the
        // host sets RUST_TEST_THREADS=1, so output cannot split the result line.
        .args(["--exact", name, "--test-threads=2"])
        .env_remove("RUST_TEST_NOCAPTURE")
        .env(MARKER, name)
        .stdout(captured.file.try_clone().unwrap())
        .stderr(captured.file.try_clone().unwrap())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            captured.file.seek(SeekFrom::Start(0)).unwrap();
            let mut text = String::new();
            captured.file.read_to_string(&mut text).unwrap();
            assert!(
                status.success(),
                "SIGPIPE-default child failed: {status}\n{text}"
            );
            let named = format!("test {name} ... ok");
            assert!(
                text.lines().any(|line| line == named)
                    && text
                        .lines()
                        .any(|line| line
                            .starts_with("test result: ok. 1 passed; 0 failed; 0 ignored;")),
                "child did not pass the exact requested case: {name}\n{text}"
            );
            return false;
        }
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("SIGPIPE-default child stalled");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
