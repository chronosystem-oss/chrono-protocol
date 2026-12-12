/*
 * chrono-protocol
 * build.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/03.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

fn main() {
    // Without -install_name, Apple ld records the -o path (the target directory) in LC_ID_DYLIB,
    // so the dylib bytes and SHA-256 would change with the build location.
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "macos" || os == "ios" {
        println!(
            "cargo:rustc-link-arg-cdylib=-Wl,-install_name,@rpath/libchrono_protocol_mls_ffi.dylib"
        );
    }
}
