/*
 * chrono-protocol
 * chrono_media_interop.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Distinct probe name prevents cross-crate example output collisions.
#[path = "mobile_interop.rs"]
mod fixture;
fn main() {
    fixture::main();
}
