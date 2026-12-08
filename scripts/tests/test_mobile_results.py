#!/usr/bin/env python3
#
# chrono-protocol
# test_mobile_results.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("mobile", Path(__file__).parents[1] / "test_mobile_native.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
INTEROP_SPEC = importlib.util.spec_from_file_location("interop", Path(__file__).parents[1] / "test_mobile_interop.py")
INTEROP = importlib.util.module_from_spec(INTEROP_SPEC)
INTEROP_SPEC.loader.exec_module(INTEROP)
PASS = "test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.1s\n"


ROOT = Path(__file__).parents[2]
SUITE_SOURCES = {
    "product_protocol": "core/e2ee-mls/ffi/tests/product_protocol.rs",
    "history06_contract": "core/e2ee-media/tests/history06_contract.rs",
    "history_ffi_contract": "core/e2ee-media/tests/history_ffi_contract.rs",
    "cancel_contract": "core/e2ee-media/tests/cancel_contract.rs",
}


class MobileAccountingTests(unittest.TestCase):
    def test_expected_counts_match_test_sources(self):
        # The exact counts guard against silently dropped cases; keep them equal to the
        # non-ignored #[test] functions so added cases cannot strand the native runner.
        self.assertEqual(set(MODULE.EXPECTED), set(SUITE_SOURCES))
        for suite, source in SUITE_SOURCES.items():
            text = (ROOT / source).read_text()
            self.assertEqual(text.count("#[ignore"), 0, source)
            self.assertEqual(MODULE.EXPECTED[suite], text.count("#[test]"), suite)

    def test_complete_expected_suite(self):
        MODULE.check_result(PASS, 10)

    def test_zero_cases_or_missing_result_refused(self):
        for value in ("", PASS.replace("10 passed", "0 passed")):
            with self.assertRaises(ValueError):
                MODULE.check_result(value, 10)

    def test_failed_ignored_measured_or_filtered_refused(self):
        for field in ("failed", "ignored", "measured", "filtered out"):
            with self.assertRaises(ValueError):
                MODULE.check_result(PASS.replace("0 " + field, "1 " + field), 10)

    def test_duplicate_result_refused(self):
        with self.assertRaises(ValueError):
            MODULE.check_result(PASS + PASS, 10)

    def test_interop_requires_one_matching_phase(self):
        success = "chrono-protocol MLS interop reply: passed\n"
        INTEROP.check_phase_result(success, "mls", "reply")
        for value in ("", success + success, success.replace("reply", "send"), success.replace("passed", "failed")):
            with self.assertRaises(ValueError):
                INTEROP.check_phase_result(value, "mls", "reply")

    def test_guard_is_not_a_python_assert(self):
        with self.assertRaises(ValueError):
            INTEROP.require(False, "refused")


if __name__ == "__main__":
    unittest.main()
