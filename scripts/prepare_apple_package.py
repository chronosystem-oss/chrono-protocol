#!/usr/bin/env python3
#
# chrono-protocol
# prepare_apple_package.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Prepare a local SPM package from verified XCFramework candidates. No upload."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import uuid
from runtime_notices import read_regular
from sign_package import verify
from export_public_source import copy_public_subtree
from package_docs import prepare_package_docs


def candidate_receipt(candidate, signed_files=None):
    data = read_regular(candidate, 'receipt.json')
    if signed_files is not None and hashlib.sha256(data).hexdigest() != signed_files.get('receipt.json'):
        raise ValueError('signed candidate receipt changed')
    receipt = json.loads(data)
    if not isinstance(receipt, dict) or not isinstance(receipt.get('files'), dict) or not receipt['files']:
        raise ValueError('candidate receipt required')
    for name, expected in receipt['files'].items():
        if signed_files is not None and signed_files.get(name) != expected:
            raise ValueError('candidate receipt differs from signed inventory')
        if hashlib.sha256(read_regular(candidate, name)).hexdigest() != expected:
            raise ValueError('candidate file mismatch')
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--public-key', type=Path)
    parser.add_argument('--version', default='1.0.0-rc.1')
    parser.add_argument('--unsigned-test-input', action='store_true')
    parser.add_argument('--codesign-identity', help='explicit external Keychain identity; never auto-select')
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    candidate = args.candidate.resolve(strict=True)
    signed = None
    if args.public_key:
        signed = verify(candidate, args.public_key, expected_version=args.version)
    elif not args.unsigned_test_input:
        raise ValueError('pinned public key required; unsigned input allowed only for an explicit local test')
    receipt = candidate_receipt(candidate, signed['files'] if signed else None)
    output = root / '.cache/spm-packages' / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    copy_public_subtree(root, 'packages/apple', output / 'package')
    package = output / 'package'
    artifacts = package / 'Artifacts'; artifacts.mkdir()
    for module in ('ChronoMLS', 'ChronoMedia'):
        source = candidate / (module + '.xcframework')
        # Copy only receipt-verified regular members, rejecting unlisted additions.
        paths = [p for p in source.rglob('*') if not p.is_dir()]
        if not paths or any(p.relative_to(candidate).as_posix() not in receipt['files'] for p in paths):
            raise ValueError('unlisted framework member')
        for path in paths:
            name = path.relative_to(candidate).as_posix()
            target = artifacts / path.relative_to(candidate)
            target.parent.mkdir(parents=True, exist_ok=True)
            data = read_regular(candidate, name)
            if hashlib.sha256(data).hexdigest() != receipt['files'][name]:
                raise ValueError('candidate changed during copy')
            target.write_bytes(data)
        if args.codesign_identity:
            command = ['codesign', '--force', '--sign', args.codesign_identity,
                       '--timestamp=none' if args.codesign_identity == '-' else '--timestamp', str(artifacts / source.name)]
            subprocess.run(command, check=True)
            subprocess.run(['codesign', '--verify', '--strict', str(artifacts / source.name)], check=True)
    for path in candidate.rglob('*'):
        name = path.relative_to(candidate).as_posix()
        if not path.is_file() or not (name.startswith('notices/') or name in ('LICENSE','LICENSE-SCOPE.md','THIRD-PARTY.md','SECURITY.md')):
            continue
        data = read_regular(candidate, name)
        if hashlib.sha256(data).hexdigest() != receipt['files'].get(name):
            raise ValueError('notice mismatch')
        target = package / name; target.parent.mkdir(parents=True, exist_ok=True); target.write_bytes(data)
    documentation = prepare_package_docs(root, 'packages/apple', package, args.version)
    (output / 'receipt.json').write_text(json.dumps({'package': str(package), 'published': False,
        'inputSigned': bool(args.public_key), 'localUnsignedTest': args.unsigned_test_input,
        'appleCodeSignature': 'ad-hoc-test' if args.codesign_identity == '-' else ('configured' if args.codesign_identity else 'not-applied'),
        'productionApproval': False, 'packageDocumentation': documentation}, indent=2)+'\n')
    print(package)


if __name__ == '__main__':
    main()
