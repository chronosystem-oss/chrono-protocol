#
# chrono-protocol
# test_package_docs.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Package-local README links must survive extraction without leaking private source."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from package_docs import LOCALES, prepare_package_docs


class PackageDocumentationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(); self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name).resolve()
        self.root = self.base / 'source'; self.root.mkdir()
        self.destination = self.base / 'package'
        self.version = '1.0.0-rc.1'
        self.files = {}
        self.add('release/targets.json', json.dumps({'schemaVersion': 1, 'version': self.version,
            'repository': {'owner': 'chronosystem-oss', 'name': 'chrono-protocol'}}))
        self.add('docs/USAGE.md', '# Usage\n\n## Durable state\n')
        for locale in LOCALES:
            name = 'README' + ('' if locale == 'en' else '.' + locale) + '.md'
            self.add('packages/web/' + name, '# Package\n\n[Japanese](README.ja.md)\n'
                '[Guide](../../docs/USAGE.md#durable-state)\n[local](#package)\n'
                '[external](https://example.invalid/path#here)\n')
        self.manifest()
    def add(self, name, text):
        path = self.root / name; path.parent.mkdir(parents=True, exist_ok=True); path.write_text(text)
        self.files[name] = text
    def manifest(self):
        (self.root / 'PUBLICATION.json').write_text(json.dumps({'schemaVersion': 1, 'files': sorted(self.files),
            'repositoryOnlyFiles': [], 'publicFixtureSHA256': {}}))
    def prepare(self):
        return prepare_package_docs(self.root, 'packages/web', self.destination, self.version)
    def test_local_siblings_and_versioned_cross_guide_anchor(self):
        receipt = self.prepare()
        output = (self.destination / 'README.md').read_text()
        self.assertIn('[Japanese](README.ja.md)', output)
        self.assertIn('(https://github.com/chronosystem-oss/chrono-protocol/blob/v1.0.0-rc.1/docs/USAGE.md#durable-state)', output)
        self.assertIn('[local](#package)', output)
        self.assertIn('[external](https://example.invalid/path#here)', output)
        self.assertEqual(len(list(self.destination.glob('README*.md'))), 7)
        self.assertEqual(receipt['files']['README.md']['sourceSHA256'], hashlib.sha256(self.files['packages/web/README.md'].encode()).hexdigest())
        self.assertEqual(receipt['files']['README.md']['renderSHA256'], hashlib.sha256(output.encode()).hexdigest())
        self.assertTrue(receipt['sourceTagLinksAreFutureReferences'])
        self.assertFalse(receipt['remoteLinksVerified'])
    def test_fenced_code_is_verbatim_for_backticks_and_tildes(self):
        blocks = '```md\n[not a live link](../../private.md)\n```\n~~~text\n[also code](../../missing.md)\n~~~\n```md\r\n[CRLF code](../../private.md)\r\n```\r\n'
        self.add('packages/web/README.md', self.files['packages/web/README.md'] + blocks)
        self.prepare()
        self.assertIn(blocks.encode(), (self.destination / 'README.md').read_bytes())
    def test_reference_definitions_and_images_are_rewritten(self):
        self.add('packages/web/README.md', '[guide][usage]\n[usage]: ../../docs/USAGE.md#durable-state "Guide"\n![image](../../docs/USAGE.md)\n')
        self.prepare(); text = (self.destination / 'README.md').read_text()
        self.assertIn('[usage]: https://github.com/chronosystem-oss/chrono-protocol/blob/v'+self.version+'/docs/USAGE.md#durable-state "Guide"', text)
        self.assertIn('![image](https://github.com/', text)
    def test_missing_unallowlisted_and_escaping_links_fail_before_output(self):
        for target in ['../../../../private.md', '../../docs/ABSENT.md', '../../docs/LOCAL.md', '/etc/passwd', '..%2f..%2f..%2fsecret', '..%5cprivate.md']:
            with self.subTest(target=target):
                (self.root / 'docs/LOCAL.md').write_text('not public')
                self.add('packages/web/README.md', '[bad]('+target+')\n')
                with self.assertRaises(ValueError): self.prepare()
                self.assertFalse(self.destination.exists())
    def test_unsafe_version_config_and_prefix_are_rejected(self):
        for version in ['../escape', '1.0.0;echo bad', '$(bad)', 'v1.0.0', '9.0.0']:
            with self.subTest(version=version), self.assertRaises(ValueError):
                prepare_package_docs(self.root, 'packages/web', self.destination, version)
        with self.assertRaises(ValueError):
            prepare_package_docs(self.root, 'packages/../web', self.destination, self.version)
        for owner, name in [('evil/owner','chrono-protocol'), ('chronosystem-oss','../escape'), ('bad_owner','chrono-protocol')]:
            with self.subTest(owner=owner, name=name):
                self.add('release/targets.json', json.dumps({'schemaVersion': 1, 'version': self.version, 'repository': {'owner': owner, 'name': name}}))
                with self.assertRaises(ValueError): self.prepare()
        self.assertFalse(self.destination.exists())
    def test_exact_locale_membership_is_required(self):
        del self.files['packages/web/README.ar.md']; self.manifest()
        with self.assertRaisesRegex(ValueError, 'seven-locale'): self.prepare()
        self.assertFalse(self.destination.exists())
    def test_source_directory_symlinks_and_unowned_output_are_rejected(self):
        with self.assertRaisesRegex(ValueError, 'repository source'):
            prepare_package_docs(self.root, 'packages/web', self.root / 'packages/web', self.version)
        with self.assertRaisesRegex(ValueError, 'escaping'):
            prepare_package_docs(self.root, 'packages/web', self.root / '.cache/../packages/web', self.version)
        target = self.base / 'real'; target.mkdir(); self.destination.symlink_to(target)
        with self.assertRaisesRegex(ValueError, 'symlink'): self.prepare()
        self.destination.unlink(); self.destination.mkdir()
        (self.destination / 'README.md').write_text('unrelated prior content')
        with self.assertRaisesRegex(ValueError, 'unowned'): self.prepare()
        self.assertEqual((self.destination / 'README.md').read_text(), 'unrelated prior content')
    def test_owned_source_copy_can_be_rendered_and_rechecked(self):
        self.destination.mkdir()
        for source, text in self.files.items():
            if source.startswith('packages/web/README'):
                (self.destination / Path(source).name).write_text(text)
        first = self.prepare(); second = self.prepare()
        self.assertEqual(first, second)
    def test_apple_prefix_uses_its_own_local_siblings(self):
        for source, text in list(self.files.items()):
            if source.startswith('packages/web/README'):
                self.add(source.replace('packages/web/', 'packages/apple/'), text)
        self.manifest()
        receipt = prepare_package_docs(self.root, 'packages/apple', self.destination, self.version)
        self.assertEqual(receipt['sourcePrefix'], 'packages/apple')
        self.assertIn('[Japanese](README.ja.md)', (self.destination / 'README.md').read_text())
