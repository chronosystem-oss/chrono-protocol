/*
 * chrono-protocol
 * sigpipe_helper_contract.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/30.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

#[path = "support/sigpipe.rs"]
mod sigpipe;
#[test]
fn missing_child_selector_cannot_count_as_a_pass() {
    let panic =
        std::panic::catch_unwind(|| sigpipe::child_case("intentionally_missing_child_case"))
            .expect_err("zero selected tests must fail the child execution guard");
    let message = panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .expect("expected assertion message");
    assert!(
        message.contains(
            "child did not pass the exact requested case: intentionally_missing_child_case"
        ),
        "unexpected failure: {message}"
    );
    assert!(
        message.contains("test result: ok. 0 passed; 0 failed; 0 ignored;"),
        "must prove a successful child with zero executed tests: {message}"
    );
}

#[test]
fn child_output_without_newline_keeps_exact_result_line() {
    if !sigpipe::child_case("child_output_without_newline_keeps_exact_result_line") {
        return;
    }
    print!("public dummy output without trailing newline");
    std::io::Write::flush(&mut std::io::stdout()).unwrap();
}
