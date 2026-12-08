#
# chrono-protocol
# test_package_signatures.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import sign_package as S


@unittest.skipUnless(shutil.which('minisign'), 'minisign executable required')
class PackageSignatureTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.package = self.root / 'package'; self.package.mkdir()
        (self.package / 'library.bin').write_bytes(b'public dummy artifact')
        self.secret = self.root / 'dummy.key'; self.public = self.root / 'dummy.pub'
        subprocess.run(['minisign', '-G', '-W', '-s', str(self.secret), '-p', str(self.public)],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        S.sign(self.package, '1.0.0-rc.1', self.secret)

    def test_original_verifies_and_version_is_pinned(self):
        self.assertEqual(len(S.verify(self.package, self.public, expected_version='1.0.0-rc.1')['files']), 1)
        with self.assertRaises(ValueError): S.verify(self.package, self.public, expected_version='1.0.0')

    def test_content_changes_and_extra_missing_files_are_rejected(self):
        file = self.package / 'library.bin'
        file.write_bytes(b'changed')
        with self.assertRaises(ValueError): S.verify(self.package, self.public)
        file.write_bytes(b'public dummy artifact')
        extra = self.package / 'extra'; extra.write_bytes(b'extra')
        with self.assertRaises(ValueError): S.verify(self.package, self.public)
        extra.unlink(); file.unlink()
        with self.assertRaises(ValueError): S.verify(self.package, self.public)

    def test_wrong_key_or_manifest_tamper_is_rejected(self):
        other = self.root / 'other.pub'
        subprocess.run(['minisign', '-G', '-W', '-s', str(self.root / 'other.key'), '-p', str(other)],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        with self.assertRaises(subprocess.CalledProcessError): S.verify(self.package, other)
        manifest = self.package / S.MANIFEST
        manifest.write_bytes(manifest.read_bytes() + b' ')
        with self.assertRaises(subprocess.CalledProcessError): S.verify(self.package, self.public)

    def test_symlinks_and_bundled_trust_are_refused(self):
        link = self.package / 'link'; link.symlink_to(self.public)
        with self.assertRaises(ValueError): S.verify(self.package, self.public)
        link.unlink()
        bundled = self.package / 'key.pub'; shutil.copyfile(self.public, bundled)
        with self.assertRaises(ValueError): S.verify(self.package, bundled)

    def test_existing_signature_is_not_overwritten(self):
        with self.assertRaises(ValueError): S.sign(self.package, '1.0.0-rc.1', self.secret)

    def test_local_build_state_cannot_enter_signed_payload(self):
        for name in ['.build', '.swiftpm', '.gradle']:
            directory=self.package/name;directory.mkdir();(directory/'state').write_bytes(b'public dummy')
            try:
                with self.assertRaisesRegex(ValueError,'private tree member refused'):
                    S.inventory(self.package)
            finally:shutil.rmtree(directory)


    def test_manifest_swap_cannot_verify_different_bytes(self):
        manifest=self.package/S.MANIFEST
        signed=manifest.read_bytes()
        (self.package/'library.bin').write_bytes(b'unsigned replacement')
        value=json.loads(signed)
        value['files']=S.inventory(self.package)
        unsigned=json.dumps(value,sort_keys=True,indent=2).encode()+b'\n'
        manifest.write_bytes(unsigned)
        real_run=subprocess.run
        def swap_during_verification(command,**kwargs):
            # The original verifier reads unsigned bytes, then minisign opens
            # this attacker-controlled path. Authenticate a different manifest.
            manifest.write_bytes(signed)
            try:return real_run(command,**kwargs)
            finally:manifest.write_bytes(unsigned)
        with mock.patch.object(S.subprocess,'run',side_effect=swap_during_verification):
            with self.assertRaises((ValueError,subprocess.CalledProcessError)):
                S.verify(self.package,self.public,expected_version='1.0.0-rc.1')


    def test_local_assistant_configuration_cannot_enter_signed_payload(self):
        for name in ['AGENTS.md','nested/AGENTS.md','.claude/settings.json',
                     '.codex/config.toml','.github/agents/helper.md']:
            path=self.package/name;path.parent.mkdir(parents=True,exist_ok=True)
            path.write_bytes(b'local-only instructions')
            try:
                with self.assertRaisesRegex(ValueError,'assistant configuration refused'):
                    S.inventory(self.package)
            finally:path.unlink()


    def test_sign_cannot_authenticate_swapped_package_manifest(self):
        package=self.root/'sign-race';package.mkdir()
        (package/'library.bin').write_bytes(b'public dummy artifact')
        real_run=subprocess.run
        def replace_manifest_during_sign(command,**kwargs):
            path=package/S.MANIFEST
            value=json.loads(path.read_bytes());value['version']='9.9.9'
            path.write_text(json.dumps(value,sort_keys=True,indent=2)+'\n')
            return real_run(command,**kwargs)
        with mock.patch.object(S.subprocess,'run',side_effect=replace_manifest_during_sign):
            with self.assertRaisesRegex(ValueError,'changed during signing'):
                S.sign(package,'1.0.0-rc.1',self.secret)
        self.assertFalse((package/S.MANIFEST).exists())
        self.assertFalse((package/S.SIGNATURE).exists())


    def test_sign_rejects_signature_path_injected_during_signing(self):
        package=self.root/'signature-race';package.mkdir()
        (package/'library.bin').write_bytes(b'public dummy artifact')
        real_run=subprocess.run
        def inject_signature(command,**kwargs):
            (package/S.SIGNATURE).write_bytes(b'unowned injected signature')
            return real_run(command,**kwargs)
        with mock.patch.object(S.subprocess,'run',side_effect=inject_signature):
            with self.assertRaisesRegex(ValueError,'changed during signing'):
                S.sign(package,'1.0.0-rc.1',self.secret)
        self.assertFalse((package/S.MANIFEST).exists())
        self.assertEqual((package/S.SIGNATURE).read_bytes(),b'unowned injected signature')

    def test_sign_rejects_payload_changed_by_signer_process(self):
        package=self.root/'payload-race';package.mkdir()
        (package/'library.bin').write_bytes(b'public dummy artifact')
        real_run=subprocess.run
        def change_payload(command,**kwargs):
            result=real_run(command,**kwargs)
            (package/'library.bin').write_bytes(b'changed during sign')
            return result
        with mock.patch.object(S.subprocess,'run',side_effect=change_payload):
            with self.assertRaisesRegex(ValueError,'changed during signing'):
                S.sign(package,'1.0.0-rc.1',self.secret)
        self.assertFalse((package/S.MANIFEST).exists())
        self.assertFalse((package/S.SIGNATURE).exists())
