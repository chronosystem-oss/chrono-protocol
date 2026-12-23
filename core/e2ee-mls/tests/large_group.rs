/*
 * chrono-protocol
 * large_group.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/23.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Roster groups far above the default budget. Run in release mode:
//! `cargo test --release --features large-roster --test large_group -- --nocapture`.
#[path = "../examples/large_group/simulation.rs"]
mod simulation;

use simulation::{default_threads, run, Plan};

#[test]
fn ten_thousand_members_share_one_group() {
    let outcome = run(&Plan {
        members: 10_000,
        batch: 1000,
        receivers: 1000,
        threads: default_threads(),
    });
    assert_eq!(outcome.members, 10_000);
    assert_eq!(outcome.commits, 10);
    assert_eq!(outcome.receivers, 1000);
    // Ten membership Commits, one key update, one removal.
    assert_eq!(outcome.epoch, 12);
}
