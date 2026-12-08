#!/usr/bin/env python3
#
# chrono-protocol
# test_memory_accounting.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("memory", Path(__file__).parents[1] / "measure_native_memory.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
PASS = "test result: ok. 1 passed; 0 failed; 0 ignored; 5 filtered out\n"


class ProcessAccountingTests(unittest.TestCase):
    def test_darwin_bytes_are_not_multiplied(self):
        self.assertEqual(MODULE.parse_rss(PASS + "  1048576 maximum resident set size\n", "Darwin"), 1048576)

    def test_linux_kbytes_are_converted(self):
        self.assertEqual(MODULE.parse_rss(PASS + " Maximum resident set size (kbytes): 1024\n", "Linux"), 1048576)

    def test_zero_cases_are_not_a_memory_pass(self):
        with self.assertRaises(ValueError):
            MODULE.parse_rss(PASS.replace("1 passed", "0 passed") + " 1024 maximum resident set size\n", "Darwin")

    def test_ambiguous_or_missing_accounting_is_refused(self):
        for suffix in ("", " 0 maximum resident set size\n", " 1024 maximum resident set size\n 2048 maximum resident set size\n"):
            with self.assertRaises(ValueError):
                MODULE.parse_rss(PASS + suffix, "Darwin")
