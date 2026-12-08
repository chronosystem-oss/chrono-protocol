#
# chrono-protocol
# test_toolchain_policy.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Prevent compiler/CI/runtime-notice drift while keeping MSRV independent."""
import hashlib
import json
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]


def pin(path):
    matches = re.findall(r'^channel\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"', path.read_text(), re.MULTILINE)
    if len(matches) != 1:
        raise ValueError('one exact compiler pin required')
    return matches[0]


class ToolchainPolicyTests(unittest.TestCase):
    def test_component_toolchains_follow_repository_pin(self):
        expected = pin(ROOT / 'rust-toolchain.toml')
        for path in (ROOT / 'core').rglob('rust-toolchain.toml'):
            self.assertEqual(pin(path), expected, str(path.relative_to(ROOT)))

    def test_ci_uses_matching_version_and_immutable_image_digest(self):
        expected = re.escape(pin(ROOT / 'rust-toolchain.toml'))
        self.assertRegex((ROOT / '.github/workflows/host-tests.yml').read_text(),
                         r'rust:' + expected + r'-bookworm@sha256:[a-f0-9]{64}')

    def test_pinned_runtime_copyright_and_licenses_have_exact_bytes(self):
        runtime = ROOT / 'notices/runtime'
        manifest = json.loads((runtime / 'manifest.json').read_text())
        prefix = 'rust-' + pin(ROOT / 'rust-toolchain.toml') + '/'
        selected = {p:d for p,d in manifest['files'].items() if p.startswith(prefix)}
        self.assertIn(prefix + 'COPYRIGHT-library.html', selected)
        self.assertIn(prefix + 'compiler-builtins-LICENSE.txt', selected)
        self.assertIn(prefix + 'licenses/MIT.txt', selected)
        for name, digest in selected.items():
            self.assertEqual(hashlib.sha256((runtime / name).read_bytes()).hexdigest(), digest)

    def test_msrv_does_not_exceed_build_toolchain(self):
        selected = tuple(map(int, pin(ROOT / 'rust-toolchain.toml').split('.')))
        for path in [*(ROOT / 'core').glob('*/Cargo.toml'), ROOT / 'core/e2ee-mls/ffi/Cargo.toml',
                     ROOT / 'core/e2ee-mls/web-adapter/Cargo.toml']:
            match = re.search(r'^rust-version\s*=\s*"([0-9.]+)"', path.read_text(), re.MULTILINE)
            version = tuple(map(int, match[1].split('.')))
            self.assertLessEqual(version + (0,) * (3-len(version)), selected)
