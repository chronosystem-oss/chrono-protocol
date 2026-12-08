#
# chrono-protocol
# test_documentation.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Guard meaningful documentation failures without rebuilding unchanged crypto."""
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[2]
def module(name,file):
    spec=importlib.util.spec_from_file_location(name,ROOT/'scripts'/file)
    mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod);return mod
CHECK=module('chrono_doc_checks','check_docs.py')
RENDER=module('chrono_doc_render','localize_docs.py')

class DocumentationTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)
    def test_missing_local_file_is_rejected(self):
        with self.assertRaisesRegex(ValueError,'missing link'):
            CHECK.check_local_links(self.root,'README.md','[read](missing.md)')
    def test_external_links_are_not_requested(self):
        self.assertEqual(CHECK.check_local_links(self.root,'README.md','[site](https://example.invalid/never-request)'),0)
    def test_link_cannot_escape_export_root(self):
        with self.assertRaisesRegex(ValueError,'escaping link'):
            CHECK.check_local_links(self.root,'README.md','[secret](../private.md)')
    def test_unicode_anchor_and_missing_anchor(self):
        (self.root/'guide.md').write_text('# 鍵の保管\n\n## Keys and state\n')
        self.assertEqual(CHECK.check_local_links(self.root,'README.md','[鍵](guide.md#鍵の保管)'),1)
        with self.assertRaisesRegex(ValueError,'missing anchor'):
            CHECK.check_local_links(self.root,'README.md','[keys](guide.md#keys-and-unknown)')
    def fixture(self):
        (self.root/'docs/i18n').mkdir(parents=True)
        source='# Fixture\n\n```sh\necho public-dummy\n```\n'
        (self.root/'fixture.md').write_text(source)
        langs=CHECK.EXPECTED[1:]
        config={'locales':CHECK.EXPECTED,'concepts':{},'documents':{'fixture.md':{
            'titles':{l:'Title '+l for l in langs},'text':{l:'Body '+l for l in langs},'concepts':[],
            'reviewedSourceSHA256':hashlib.sha256(source.encode()).hexdigest()}}}
        (self.root/'docs/i18n/catalog.json').write_text(json.dumps(config))
    def test_source_change_requires_explicit_translation_review(self):
        self.fixture();(self.root/'fixture.md').write_text('# New semantics\n')
        with self.assertRaisesRegex(ValueError,'Review all locale editions'):
            RENDER.render(self.root)
    def test_arabic_keeps_code_verbatim_and_ltr(self):
        self.fixture();result=RENDER.render(self.root)
        self.assertIn('<div dir="rtl">',result['fixture.ar.md'])
        self.assertIn('<div dir="ltr">\n\n```sh\necho public-dummy\n```',result['fixture.ar.md'])
    def test_real_documentation_and_allowlist(self):
        result=CHECK.check(ROOT)
        self.assertEqual(result['locales'],CHECK.EXPECTED)
        self.assertGreater(result['localLinksChecked'],100)
