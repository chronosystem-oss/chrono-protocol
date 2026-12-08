/*
 * chrono-protocol
 * cancel_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

use chrono_protocol_media::{
    random, transform_file_cancellable, transform_file_verified, Binding, Error, Purpose, CHUNK,
};
use std::path::PathBuf;
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let mut id = [0; 16];
        random(&mut id).unwrap();
        let path = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("safetap-media-cancel-{}", u128::from_be_bytes(id)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn p(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
    fn entries(&self) -> usize {
        std::fs::read_dir(&self.0).unwrap().count()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn pre_cancel_performs_no_file_io() {
    let d = Dir::new();
    let result = transform_file_cancellable(
        &d.p("absent"),
        &d.p("output"),
        &[7; 32],
        &Binding([1; 65]),
        Purpose::Media,
        1,
        false,
        None,
        &mut || true,
    );
    assert_eq!(result, Err(Error::Cancelled));
    assert_eq!(d.entries(), 0);
}
#[test]
fn cancel_during_seal_does_not_publish_and_cleans_stage() {
    let d = Dir::new();
    std::fs::write(d.p("input"), vec![45; CHUNK * 3]).unwrap();
    let mut calls = 0;
    let result = transform_file_cancellable(
        &d.p("input"),
        &d.p("output"),
        &[7; 32],
        &Binding([1; 65]),
        Purpose::Media,
        (CHUNK * 3) as u64,
        false,
        None,
        &mut || {
            calls += 1;
            calls >= 6
        },
    );
    assert_eq!(result, Err(Error::Cancelled));
    assert!(calls >= 6);
    assert!(!d.p("output").exists());
    assert_eq!(d.entries(), 1);
}
#[test]
fn cancel_during_open_does_not_publish_partial_plaintext() {
    let d = Dir::new();
    std::fs::write(d.p("input"), vec![45; CHUNK * 3]).unwrap();
    let digest = transform_file_verified(
        &d.p("input"),
        &d.p("cipher"),
        &[7; 32],
        &Binding([1; 65]),
        Purpose::Media,
        (CHUNK * 3) as u64,
        false,
        None,
    )
    .unwrap();
    let mut calls = 0;
    let result = transform_file_cancellable(
        &d.p("cipher"),
        &d.p("output"),
        &[7; 32],
        &Binding([1; 65]),
        Purpose::Media,
        (CHUNK * 3) as u64,
        true,
        Some(&digest),
        &mut || {
            calls += 1;
            calls >= 6
        },
    );
    assert_eq!(result, Err(Error::Cancelled));
    assert!(!d.p("output").exists());
    assert_eq!(d.entries(), 2);
}
#[test]
fn cancellation_never_modifies_existing_destination() {
    let d = Dir::new();
    std::fs::write(d.p("input"), vec![45; CHUNK * 3]).unwrap();
    std::fs::write(d.p("output"), b"old immutable object").unwrap();
    let mut calls = 0;
    let result = transform_file_cancellable(
        &d.p("input"),
        &d.p("output"),
        &[7; 32],
        &Binding([1; 65]),
        Purpose::Media,
        (CHUNK * 3) as u64,
        false,
        None,
        &mut || {
            calls += 1;
            calls >= 6
        },
    );
    assert_eq!(result, Err(Error::Cancelled));
    assert_eq!(
        std::fs::read(d.p("output")).unwrap(),
        b"old immutable object"
    );
    assert_eq!(d.entries(), 2);
}
#[test]
fn another_thread_can_cancel_an_already_running_transform() {
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Barrier,
    };
    let d = Dir::new();
    std::fs::write(d.p("input"), vec![45; CHUNK * 3]).unwrap();
    let reached = Arc::new(Barrier::new(2));
    let acknowledged = Arc::new(Barrier::new(2));
    let flag = Arc::new(AtomicBool::new(false));
    let r = reached.clone();
    let a = acknowledged.clone();
    let f = flag.clone();
    let worker = std::thread::spawn(move || {
        r.wait();
        f.store(true, Ordering::Release);
        a.wait();
    });
    let mut calls = 0;
    let result = transform_file_cancellable(
        &d.p("input"),
        &d.p("output"),
        &[7; 32],
        &Binding([1; 65]),
        Purpose::Media,
        (CHUNK * 3) as u64,
        false,
        None,
        &mut || {
            calls += 1;
            if calls == 6 {
                reached.wait();
                acknowledged.wait();
            }
            flag.load(Ordering::Acquire)
        },
    );
    worker.join().unwrap();
    assert_eq!(result, Err(Error::Cancelled));
    assert!(!d.p("output").exists());
    assert_eq!(d.entries(), 1);
}
