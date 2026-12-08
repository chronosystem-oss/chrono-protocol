#
# chrono-protocol
# test_source_hygiene.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Prevent missing files and path escapes from producing a false clean scan."""
import importlib.util
import json
from pathlib import Path
import shutil
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[2]
SPEC=importlib.util.spec_from_file_location('chrono_hygiene',ROOT/'scripts/check_source_hygiene.py')
MODULE=importlib.util.module_from_spec(SPEC);SPEC.loader.exec_module(MODULE)

class SourceHygieneTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.base=Path(self.temp.name);self.root=self.base/'sdk';(self.root/'scripts').mkdir(parents=True)
        shutil.copyfile(ROOT/'scripts/export_public_source.py',self.root/'scripts/export_public_source.py')
    def manifest(self,names):
        (self.root/'PUBLICATION.json').write_text(json.dumps({'files':names}))
    def test_missing_public_file_fails_instead_of_being_skipped(self):
        self.manifest(['missing.md'])
        with self.assertRaisesRegex(ValueError,'missing source file'):MODULE.check(self.root)
    def test_parent_and_absolute_paths_rejected_before_read(self):
        outside=self.base/'outside.txt';outside.write_text('private local bytes')
        for path in ['../outside.txt',str(outside)]:
            self.manifest([path])
            with self.assertRaisesRegex(ValueError,'invalid source path'):MODULE.check(self.root)
    def test_symlink_ancestor_rejected(self):
        outside=self.base/'private';outside.mkdir();(outside/'data.txt').write_text('private')
        (self.root/'link').symlink_to(outside,target_is_directory=True);self.manifest(['link/data.txt'])
        with self.assertRaisesRegex(ValueError,'source symlink refused'):MODULE.check(self.root)
    def test_regular_owned_file_scanned(self):
        (self.root/'source.rs').write_text('// Copyright Chronosystem Co., Ltd.\nuse std::io::Cursor;\n')
        self.manifest(['source.rs']);result=MODULE.check(self.root)
        self.assertEqual(result['filesScanned'],1);self.assertEqual(result['findings'],[])
