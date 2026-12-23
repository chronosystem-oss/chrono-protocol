/*
 * chrono-protocol
 * main.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/23.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! A 10,000-member MLS group on one computer:
//!
//! ```sh
//! cargo run --release --locked --manifest-path core/e2ee-mls/Cargo.toml \
//!   --features large-roster --example large_group -- [members] [receivers]
//! ```
//!
//! `receivers` is the number of members that really join and decrypt (default 20).
//! The `large-roster` feature raises the library's budgets for this example only; the
//! SDK packages keep the default of 100 members.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "a check that fails must stop this demonstration"
)]
mod simulation;

use chrono_protocol_mls::roster::MAX_ROSTER_MEMBERS;

fn argument(position: usize, default: usize) -> usize {
    std::env::args().nth(position).map_or(default, |value| {
        value
            .parse()
            .expect("usage: large_group [members] [receivers]")
    })
}

fn main() {
    let members = argument(1, MAX_ROSTER_MEMBERS);
    assert!(
        (4..=MAX_ROSTER_MEMBERS).contains(&members),
        "members must be between 4 and {MAX_ROSTER_MEMBERS}"
    );
    let outcome = simulation::run(&simulation::Plan {
        members,
        batch: 1000,
        receivers: argument(2, 20),
        threads: simulation::default_threads(),
    });
    println!(
        "{} members, {} membership Commits, {} members checked, final epoch {}",
        outcome.members, outcome.commits, outcome.receivers, outcome.epoch
    );
}
