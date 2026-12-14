/*
 * chrono-protocol
 * state_residue.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/14.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! A rejected request must not free an unwiped copy of a JSON `state` array,
//! even when parsing fails after that field. Dummy marker bytes only.
use chrono_protocol_mls_ffi::{
    st_mls_evaluate, st_mls_evaluate_separate, st_mls_free, st_mls_free_separate,
};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const MARKER: [u8; 8] = [0xc3, 0x9e, 0x51, 0x07, 0xf2, 0x6b, 0x1d, 0xa4];
static ARMED: AtomicBool = AtomicBool::new(false);
static HITS: AtomicUsize = AtomicUsize::new(0);

struct Watch;
fn contains_marker(bytes: &[u8]) -> bool {
    bytes.windows(MARKER.len()).any(|window| window == MARKER)
}
unsafe impl GlobalAlloc for Watch {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr is a live allocation of layout.size() bytes until freed below.
        if ARMED.load(Ordering::SeqCst)
            && contains_marker(unsafe { std::slice::from_raw_parts(ptr, layout.size()) })
        {
            HITS.fetch_add(1, Ordering::SeqCst);
        }
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // Route growth through dealloc so a moved-out old buffer is inspected too.
        let next = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        let new = unsafe { self.alloc(next) };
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

fn marker_array(n: usize) -> String {
    let values: Vec<String> = MARKER.iter().cycle().take(n).map(u8::to_string).collect();
    format!("[{}]", values.join(","))
}

fn residue(metadata: &[u8], separate: bool) -> usize {
    HITS.store(0, Ordering::SeqCst);
    ARMED.store(true, Ordering::SeqCst);
    if separate {
        // SAFETY: metadata is live for the call; no state range is passed.
        let out = unsafe {
            st_mls_evaluate_separate(metadata.as_ptr(), metadata.len(), std::ptr::null(), 0)
        };
        ARMED.store(false, Ordering::SeqCst);
        unsafe { st_mls_free_separate(out) };
    } else {
        // SAFETY: metadata is live for the call.
        let out = unsafe { st_mls_evaluate(metadata.as_ptr(), metadata.len()) };
        ARMED.store(false, Ordering::SeqCst);
        unsafe { st_mls_free(out) };
    }
    HITS.load(Ordering::SeqCst)
}

#[test]
fn rejected_json_state_is_wiped_even_when_a_later_field_fails() {
    let state = marker_array(4096);
    for (metadata, separate) in [
        (
            format!(r#"{{"operation":"key_package","state":{state}}}"#),
            true,
        ),
        (
            format!(r#"{{"operation":"key_package","state":{state},"unexpected":1}}"#),
            true,
        ),
        (
            format!(r#"{{"operation":"key_package","state":{state},"state":null}}"#),
            true,
        ),
        (
            format!(r#"{{"operation":"key_package","state":{state},"#),
            true,
        ),
        (
            format!(r#"{{"operation":"key_package","state":{state},"unexpected":1}}"#),
            false,
        ),
        (
            format!(r#"{{"operation":"key_package","state":{state},"state":null}}"#),
            false,
        ),
    ] {
        assert_eq!(residue(metadata.as_bytes(), separate), 0, "{metadata:.60}");
    }
}
