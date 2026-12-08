#
# chrono-protocol
# test_dalek_runner.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Prevent a cfg-disabled test run from satisfying the native regression gate."""
import importlib.util
from pathlib import Path
import unittest
spec = importlib.util.spec_from_file_location('dalek_runner', Path(__file__).resolve().parents[1] / 'test_dalek.py')
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


class DalekRunnerTests(unittest.TestCase):
    def test_zero_skipped_and_different_cases_fail(self):
        for output in [
            'test result: ok. 0 passed; 0 failed; 0 ignored;',
            'test wanted ... ignored\ntest result: ok. 0 passed; 0 failed; 1 ignored;',
            'test wrong ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;',
        ]:
            with self.assertRaises(ValueError):
                runner.checked_cases(output, ['wanted'])

    def test_exact_successful_case_is_required(self):
        runner.checked_cases('test wanted ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;', ['wanted'])
