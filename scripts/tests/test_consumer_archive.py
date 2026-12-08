#
# chrono-protocol
# test_consumer_archive.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import importlib.util
from pathlib import Path
import tempfile
import unittest
import warnings
import zipfile
SPEC=importlib.util.spec_from_file_location('android_builder',Path(__file__).resolve().parents[1]/'build_android_binding.py')
B=importlib.util.module_from_spec(SPEC);SPEC.loader.exec_module(B)
class ConsumerArchiveTests(unittest.TestCase):
    def test_regular_members_are_accepted(self):
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/'input.aar'
            with zipfile.ZipFile(path,'w') as z:z.writestr('classes.jar',b'public dummy')
            B.validate_consumer_archive(path)
    def test_traversal_absolute_and_backslash_paths_are_rejected(self):
        for name in ['../outside','/absolute','safe/../../outside','unsafe\\path','./classes.jar','safe//file']:
            with tempfile.TemporaryDirectory() as temp:
                path=Path(temp)/'input.aar'
                with zipfile.ZipFile(path,'w') as z:z.writestr(name,b'public dummy')
                with self.assertRaises(ValueError):B.validate_consumer_archive(path)
    def test_symlink_and_duplicate_members_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/'input.aar'
            info=zipfile.ZipInfo('symlink');info.create_system=3;info.external_attr=0o120777<<16
            with zipfile.ZipFile(path,'w') as z:z.writestr(info,b'outside')
            with self.assertRaises(ValueError):B.validate_consumer_archive(path)
            with warnings.catch_warnings():
                warnings.simplefilter('ignore',UserWarning)
                with zipfile.ZipFile(path,'w') as z:z.writestr('classes.jar',b'one');z.writestr('classes.jar',b'two')
            with self.assertRaises(ValueError):B.validate_consumer_archive(path)
