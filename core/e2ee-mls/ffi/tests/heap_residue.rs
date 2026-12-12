/*
 * chrono-protocol
 * heap_residue.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/07.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Heap residue of secret request fields across the C ABI.
//!
//! A watching allocator scans every block freed while armed for a marker that
//! only the secret input bytes carry. `realloc` is modelled as allocate, copy and
//! free, so a buffer that grows by reallocation is checked as well. The request
//! JSON itself holds decimal text, never the raw marker; the marker bytes exist
//! only after the library decodes them. Dummy values only; nothing is printed.
use chrono_protocol_mls_ffi::{st_mls_evaluate, st_mls_free};
use serde_json::{json, Value};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use zeroize::Zeroize;

const MARKER: [u8; 8] = [0xc3, 0x9e, 0x51, 0x07, 0xf2, 0x6b, 0x1d, 0xa4];

static ARMED: AtomicBool = AtomicBool::new(false);
static HITS: AtomicUsize = AtomicUsize::new(0);
static SERIAL: Mutex<()> = Mutex::new(());

struct Watch;

fn contains_marker(bytes: &[u8]) -> bool {
    bytes.windows(MARKER.len()).any(|window| window == MARKER)
}

// SAFETY: every call delegates to `System` with the caller's layout; the scan only
// reads the block being freed, which the caller still owns until `dealloc`.
unsafe impl GlobalAlloc for Watch {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ARMED.load(Ordering::SeqCst)
            && contains_marker(unsafe { std::slice::from_raw_parts(ptr, layout.size()) })
        {
            HITS.fetch_add(1, Ordering::SeqCst);
        }
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        let new = unsafe { self.alloc(new_layout) };
        if !new.is_null() {
            unsafe {
                std::ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
                self.dealloc(ptr, layout);
            }
        }
        new
    }
}

#[global_allocator]
static WATCH: Watch = Watch;

/// Marker bytes as a JSON array; the test never holds them as raw bytes.
fn secret(length: usize) -> Value {
    Value::Array(
        (0..length)
            .map(|i| json!(MARKER[i % MARKER.len()]))
            .collect(),
    )
}

/// Runs one C ABI call while armed and returns the number of freed blocks that
/// still carried the marker, with the returned status.
fn residue(request: Value) -> (usize, Value) {
    let _serial = SERIAL.lock().unwrap();
    let mut encoded = serde_json::to_vec(&request).unwrap();
    drop(request);
    assert!(!contains_marker(&encoded));
    HITS.store(0, Ordering::SeqCst);
    ARMED.store(true, Ordering::SeqCst);
    // SAFETY: the borrowed allocation remains live for the synchronous call.
    let buffer = unsafe { st_mls_evaluate(encoded.as_ptr(), encoded.len()) };
    ARMED.store(false, Ordering::SeqCst);
    let hits = HITS.load(Ordering::SeqCst);
    // SAFETY: output is an exact live buffer returned by this library.
    let response: Value =
        serde_json::from_slice(unsafe { std::slice::from_raw_parts(buffer.ptr, buffer.len) })
            .unwrap();
    // SAFETY: no borrowed output remains, and it is freed once unchanged.
    unsafe { st_mls_free(buffer) };
    encoded.zeroize();
    (hits, response)
}

fn manifest(content_key: Value) -> Value {
    json!({"blob_id":vec![1;16],"representation_id":vec![2;16],"content_key":content_key,
        "cipher_sha256":vec![3;32],"plaintext_length":1,"file_name":"a.bin","mime_type":"application/octet-stream",
        "width":0,"height":0,"duration_ms":0,"format_version":1})
}

#[test]
fn the_watch_detects_a_freed_unwiped_marker() {
    let _serial = SERIAL.lock().unwrap();
    let mut bytes = Vec::with_capacity(64);
    bytes.extend((0..64).map(|i| MARKER[i % MARKER.len()]));
    HITS.store(0, Ordering::SeqCst);
    ARMED.store(true, Ordering::SeqCst);
    drop(bytes);
    let mut wiped = Vec::with_capacity(64);
    wiped.extend((0..64).map(|i| MARKER[i % MARKER.len()]));
    wiped.zeroize();
    drop(wiped);
    ARMED.store(false, Ordering::SeqCst);
    assert!(
        HITS.load(Ordering::SeqCst) == 1,
        "one unwiped and one wiped block"
    );
}

#[test]
fn plaintext_body_leaves_no_unwiped_copy_when_decoded() {
    // No state: the call fails after the request is decoded and dropped.
    let (hits, response) = residue(json!({"operation":"send","body":secret(4096)}));
    assert!(response["status"] != 0);
    assert!(hits == 0, "freed blocks with plaintext: {hits}");
}

#[test]
fn json_state_leaves_no_unwiped_copy_when_decoded() {
    let (hits, response) = residue(json!({"operation":"key_package","state":secret(4096)}));
    assert!(response["status"] != 0);
    assert!(hits == 0, "freed blocks with state bytes: {hits}");
}

#[test]
fn attachment_content_key_leaves_no_unwiped_copy_when_decoded() {
    let (hits, response) = residue(json!({"operation":"send_bound_attachments","body":[],
        "attachments":[manifest(secret(32))]}));
    assert!(response["status"] != 0);
    assert!(hits == 0, "freed blocks with a content key: {hits}");
}
