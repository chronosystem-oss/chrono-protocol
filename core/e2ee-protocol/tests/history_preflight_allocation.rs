/*
 * chrono-protocol
 * history_preflight_allocation.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! A rejection alone is insufficient: malformed repeated fields must not allocate models.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};
std::thread_local! {
    static ACTIVE:Cell<bool> = const {Cell::new(false)};
    static MAX:Cell<usize> = const {Cell::new(0)};
}
fn observe(size: usize) {
    let _ = ACTIVE.try_with(|active| {
        if active.get() {
            let _ = MAX.try_with(|max| max.set(max.get().max(size)));
        }
    });
}
struct Observed;
unsafe impl GlobalAlloc for Observed {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        observe(layout.size());
        // SAFETY: forward the caller's unchanged layout to the system allocator.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: allocation ownership/layout are unchanged from the caller.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        observe(size);
        // SAFETY: forward the same live allocation and requested new size.
        unsafe { System.realloc(ptr, layout, size) }
    }
}
#[global_allocator]
static ALLOCATOR: Observed = Observed;
#[test]
fn repeated_empty_attachments_reject_without_allocating_models() {
    let input = [0x8a, 0x01, 0x00].repeat(10_000);
    MAX.with(|max| max.set(0));
    ACTIVE.with(|active| active.set(true));
    let result = chrono_protocol_codec::history::HistoryMessage::decode_canonical(&input);
    ACTIVE.with(|active| active.set(false));
    assert!(result.is_err());
    MAX.with(|max| {
        assert_eq!(
            max.get(),
            0,
            "preflight must precede allocating protobuf decode"
        )
    });
}
