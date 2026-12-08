#!/usr/bin/env python3
#
# chrono-protocol
# test_verify_extraction.py
#
# Created by Kimiharu Miyakoshi on 2026/10/28.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import importlib.util
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("verify_extraction", Path(__file__).parents[1] / "verify_extraction.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class ManifestBoundaryTests(unittest.TestCase):
    def test_relative_source_is_allowed(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.assertEqual(MODULE.contained(root, "core/core/Cargo.toml"), root / "core/core/Cargo.toml")

    def test_absolute_path_is_refused(self):
        with self.assertRaises(ValueError):
            MODULE.contained(Path("/tmp"), "/etc/passwd")

    def test_parent_traversal_is_refused(self):
        with self.assertRaises(ValueError):
            MODULE.contained(Path("/tmp"), "core/../../etc/passwd")

    def test_outside_parent_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as directory, tempfile.TemporaryDirectory() as outside:
            root = Path(directory)
            (root / "escape").symlink_to(outside, target_is_directory=True)
            with self.assertRaises(ValueError):
                MODULE.contained(root, "escape/private.txt")

    def test_file_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "source").write_text("public dummy")
            (root / "alias").symlink_to(root / "source")
            with self.assertRaises(ValueError):
                MODULE.contained(root, "alias")
