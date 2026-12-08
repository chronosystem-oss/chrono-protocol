/*
 * chrono-protocol
 * native_history_probe.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Tiny public dummy archive04 fixture. Never accepts runtime keys or user data.
#[path = "../../tests/support/history_fixture.rs"]
mod fixture;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 || fixture::write(std::path::Path::new(&args[1])).is_err() {
        eprintln!("archive04 fixture failed");
        std::process::exit(1);
    }
    println!("public dummy archive04 fixture ready");
}
