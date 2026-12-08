#!/usr/bin/env python3
#
# chrono-protocol
# test_notice_paths.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("notices", Path(__file__).parents[1] / "collect_notices.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class NoticePathTests(unittest.TestCase):
    def test_nonstandard_crabgrind_license_directory_is_collected(self):
        self.assertTrue(MODULE.is_notice_path(Path("LICENSE/MIT.LICENSE")))
        self.assertTrue(MODULE.is_notice_path(Path("LICENSE/valgrind.h.LICENSE")))

    def test_r_efi_authors_license_and_copyright_is_collected(self):
        self.assertTrue(MODULE.is_notice_path(Path("AUTHORS")))

    def test_spdx_directory_and_standard_notices_are_collected(self):
        for path in ("LICENSES/MIT.txt", "LICENSE-APACHE", "NOTICE", "sub/COPYING.txt"):
            self.assertTrue(MODULE.is_notice_path(Path(path)))

    def test_unrelated_sources_are_not_notice_files(self):
        for path in ("src/main.rs", "tests/license_parser.rs", "README.md"):
            self.assertFalse(MODULE.is_notice_path(Path(path)))


if __name__ == "__main__":
    unittest.main()
