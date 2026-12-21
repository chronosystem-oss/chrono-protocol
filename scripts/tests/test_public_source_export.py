#!/usr/bin/env python3
#
# chrono-protocol
# test_public_source_export.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import hashlib
import importlib.util
import json
import subprocess
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location('public_source_export', Path(__file__).parents[1] / 'export_public_source.py')
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class PublicSourceExportTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name)
        self.root = self.base / 'sdk'
        self.root.mkdir()
        self.output = self.base / 'export'

    def manifest(self, files, fixtures=None):
        (self.root / 'PUBLICATION.json').write_text(json.dumps({
            'schemaVersion': 1, 'files': files, 'publicFixtureSHA256': fixtures or {},
            'repositoryOnlyFiles': [],
        }))

    def test_only_explicit_source_is_copied_without_history_cache_or_private_docs(self):
        (self.root / 'README.md').write_text('Public dummy')
        (self.root / '.cache').mkdir()
        (self.root / '.cache/private.log').write_text('Must stay local')
        (self.root / 'internal.md').write_text('Not selected')
        self.manifest(['README.md'])
        receipt = MODULE.export(self.root, self.output)
        self.assertEqual(set(p.name for p in self.output.iterdir()), {'README.md', 'EXPORT-MANIFEST.json'})
        self.assertFalse(receipt['containsGitHistory'])

    def git_tracked(self, *names):
        subprocess.run(['git', 'init', '-q'], cwd=self.root, check=True)
        subprocess.run(['git', 'add', '--', *names], cwd=self.root, check=True)

    def test_tracked_receipt_of_a_previous_export_is_regenerated_not_refused(self):
        # The public repository is an export, so it tracks the receipt too.
        (self.root / 'README.md').write_text('Public dummy')
        (self.root / 'EXPORT-MANIFEST.json').write_text('{"stale": true}\n')
        self.manifest(['PUBLICATION.json', 'README.md'])
        self.git_tracked('README.md', 'PUBLICATION.json', 'EXPORT-MANIFEST.json')
        receipt = MODULE.export(self.root, self.output)
        self.assertEqual(set(p.name for p in self.output.iterdir()),
                         {'PUBLICATION.json', 'README.md', 'EXPORT-MANIFEST.json'})
        self.assertEqual(json.loads((self.output / 'EXPORT-MANIFEST.json').read_text()), receipt)
        self.assertNotIn('EXPORT-MANIFEST.json', receipt['files'])

    def test_other_unclassified_tracked_files_are_still_refused_beside_the_receipt(self):
        (self.root / 'README.md').write_text('Public dummy')
        (self.root / 'EXPORT-MANIFEST.json').write_text('{}\n')
        (self.root / 'internal.md').write_text('Not classified')
        self.manifest(['PUBLICATION.json', 'README.md'])
        self.git_tracked('README.md', 'PUBLICATION.json', 'EXPORT-MANIFEST.json', 'internal.md')
        with self.assertRaisesRegex(ValueError, 'internal.md'):
            MODULE.export(self.root, self.output)
        self.assertFalse(self.output.exists())

    def test_parent_escape_is_rejected_before_output(self):
        self.manifest(['../private.txt'])
        with self.assertRaises(ValueError):
            MODULE.export(self.root, self.output)
        self.assertFalse(self.output.exists())

    def test_symlink_input_is_rejected(self):
        (self.base / 'private').write_text('Must not export')
        (self.root / 'source').symlink_to(self.base / 'private')
        self.manifest(['source'])
        with self.assertRaises(ValueError):
            MODULE.export(self.root, self.output)

    def test_cache_path_cannot_be_allowlisted(self):
        for name in ['.git/config', '.build/state', '.swiftpm/state', '.gradle/state']:
            self.manifest([name])
            with self.assertRaisesRegex(ValueError, 'private/cache path refused'):
                MODULE.export(self.root, self.output)

    def test_private_key_content_is_rejected_without_printing_it(self):
        (self.root / 'bad.txt').write_bytes(b'-----BEGIN ' + b'PRIVATE KEY-----')
        self.manifest(['bad.txt'])
        with self.assertRaisesRegex(ValueError, 'private-key-marker'):
            MODULE.export(self.root, self.output)
        self.assertFalse(self.output.exists())

    def test_only_exact_public_test_fixture_hash_is_allowed(self):
        name = 'dummy.der'
        data = b'public upstream test vector'
        (self.root / name).write_bytes(data)
        self.manifest([name], {name: hashlib.sha256(data).hexdigest()})
        MODULE.export(self.root, self.output)
        (self.root / name).write_bytes(b'different material')
        with self.assertRaisesRegex(ValueError, 'fixture changed'):
            MODULE.export(self.root, self.base / 'second')

    def test_existing_output_is_not_overwritten(self):
        (self.root / 'README.md').write_text('Public dummy')
        self.manifest(['README.md'])
        self.output.mkdir()
        with self.assertRaises(ValueError):
            MODULE.export(self.root, self.output)

    def test_missing_allowlisted_source_is_rejected(self):
        self.manifest(['missing'])
        with self.assertRaises(ValueError):
            MODULE.export(self.root, self.output)


    def test_assistant_configuration_cannot_be_force_allowlisted(self):
        for name in ['AGENTS.md', 'nested/AGENTS.md', 'CLAUDE.md', '.claude/settings.json',
                     '.codex/config.toml', '.cursor/rules/demo.mdc', '.github/agents/demo.md',
                     '.github/instructions/demo.instructions.md', '.github/prompts/demo.prompt.md',
                     'nested/demo.agent.md', '.aider.conf.yml', '.mcp.json', 'AGENTS.override.md',
                     '.github/skills/demo/SKILL.md', 'opencode.json', '.skills/demo/config.json']:
            with self.subTest(name=name):
                path=self.root/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text('local')
                self.manifest([name], {name:hashlib.sha256(b'local').hexdigest()})
                with self.assertRaisesRegex(ValueError,'assistant configuration refused'):
                    MODULE.export(self.root,self.output)
                self.assertFalse(self.output.exists())

    def test_assistant_attribution_is_rejected_even_with_fixture_exception(self):
        for prefix in ['// Created by ', '# Generated with ', 'Co-authored-by: ', 'Author: ']:
            data=(prefix+'Chat'+'GPT'+'\n').encode()
            (self.root/'source.txt').write_bytes(data)
            self.manifest(['source.txt'], {'source.txt':hashlib.sha256(data).hexdigest()})
            with self.assertRaisesRegex(ValueError,'assistant attribution refused'):
                MODULE.export(self.root,self.output)
            self.assertFalse(self.output.exists())

    def test_ordinary_cursor_and_company_attribution_are_preserved(self):
        data=b'// Copyright Chronosystem Co., Ltd.\nuse std::io::Cursor;\nlet cursor = Cursor::new([]);\n'
        (self.root/'source.rs').write_bytes(data)
        self.manifest(['source.rs'])
        MODULE.export(self.root,self.output)
        self.assertEqual((self.output/'source.rs').read_bytes(),data)

    def test_hosted_ci_workflow_is_refused(self):
        name='.github/workflows/docs.yml'
        path=self.root/name;path.parent.mkdir(parents=True);path.write_text('name: documentation\n')
        self.manifest([name])
        with self.assertRaisesRegex(ValueError,'hosted CI workflow refused'):
            MODULE.export(self.root,self.output)
        self.assertFalse(self.output.exists())

    def test_package_subtree_excludes_unapproved_local_files(self):
        for prefix in ['packages/apple', 'packages/web/src']:
            with self.subTest(prefix=prefix):
                source=self.root/prefix;source.mkdir(parents=True,exist_ok=True)
                (source/'source.txt').write_text('public dummy source')
                (source/'AGENTS.md').write_text('local instructions')
                (source/'.env').write_text('local configuration')
                (source/'.claude').mkdir(exist_ok=True)
                (source/'.claude/config.json').write_text('local')
                self.manifest([prefix+'/source.txt'])
                out=self.base/('copy-'+prefix.replace('/','-'))
                MODULE.copy_public_subtree(self.root,prefix,out)
                self.assertEqual([p.name for p in out.iterdir()],['source.txt'])

    def test_package_subtree_uses_guarded_bytes_and_refuses_unsafe_members(self):
        source=self.root/'packages/apple';source.mkdir(parents=True)
        (source/'source.txt').write_text('public')
        (source/'AGENTS.md').write_text('local')
        self.manifest(['packages/apple/source.txt','packages/apple/AGENTS.md'])
        with self.assertRaisesRegex(ValueError,'assistant configuration refused'):
            MODULE.copy_public_subtree(self.root,'packages/apple',self.output)
        self.assertFalse(self.output.exists())
