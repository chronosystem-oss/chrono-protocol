/*
 * chrono-protocol
 * thousand_members.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/12/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! The largest group of the default build, with every member taking part. Run in release
//! mode: `cargo test --release --test thousand_members -- --ignored --nocapture`.
#![cfg(not(feature = "large-roster"))]
#[path = "../examples/large_group/simulation.rs"]
mod simulation;

use chrono_protocol_mls::roster::MAX_ROSTER_MEMBERS;
use simulation::{default_threads, run, Plan};

#[test]
#[ignore = "half a minute in release mode; scripts/collect_mls_evidence.py runs it"]
fn everybody_in_the_largest_default_group_takes_part() {
    assert_eq!(MAX_ROSTER_MEMBERS, 1000);
    // One Commit invites everybody, which makes the largest Commit and Welcome.
    let outcome = run(&Plan {
        members: 1000,
        batch: 999,
        receivers: 999,
        threads: default_threads(),
    });
    assert_eq!(outcome.members, 1000);
    assert_eq!(outcome.commits, 1);
    assert_eq!(outcome.receivers, 999);
    // One membership Commit, one key update, one removal.
    assert_eq!(outcome.epoch, 3);
}
