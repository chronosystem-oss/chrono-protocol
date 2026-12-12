/*
 * chrono-protocol
 * build.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

#[allow(
    clippy::expect_used,
    reason = "a build without the verified libsodium must stop with this message"
)]
fn main() {
    // Without -install_name, Apple ld records the -o path (the target directory) in LC_ID_DYLIB,
    // so the dylib bytes and SHA-256 would change with the build location.
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "macos" || os == "ios" {
        println!(
            "cargo:rustc-link-arg-cdylib=-Wl,-install_name,@rpath/libchrono_protocol_media.dylib"
        );
    }
    println!("cargo:rerun-if-env-changed=SAFETAP_SODIUM_LIB_DIR");
    let path = std::env::var("SAFETAP_SODIUM_LIB_DIR").expect(
        "set SAFETAP_SODIUM_LIB_DIR to the verified libsodium 1.0.22 static library directory",
    );
    assert!(std::path::Path::new(&path).join("libsodium.a").is_file());
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=sodium");
}
