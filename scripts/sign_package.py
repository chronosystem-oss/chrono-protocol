#!/usr/bin/env python3
#
# chrono-protocol
# sign_package.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Sign/verify an exact package tree with an externally trusted minisign key.

Not Apple code signing, APK signing, Maven Central PGP or npm provenance.
Never generates a release key, publishes, or trusts a key supplied by the artifact.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from runtime_notices import read_regular, tree_files, relative_name
from export_public_source import is_ai_config_path

MANIFEST = 'ARTIFACTS.json'
SIGNATURE = MANIFEST + '.minisig'


def inventory(root):
    names = tree_files(root) - {MANIFEST, SIGNATURE}
    if not names:
        raise ValueError('empty package')
    for name in names:
        if is_ai_config_path(name):
            raise ValueError('assistant configuration refused')
        parts = Path(name).parts
        if any(p in {'.git', '.cache', 'node_modules', '.gradle', '.build', '.swiftpm'} or p.startswith('.env') for p in parts):
            raise ValueError('private tree member refused')
        if Path(name).suffix.lower() in {'.key', '.p8', '.p12', '.pfx', '.jks', '.keystore', '.pem', '.mobileprovision'}:
            raise ValueError('signing material refused')
    return {name: hashlib.sha256(read_regular(root, name)).hexdigest() for name in sorted(names)}


def sign(root, version, secret_key, executable='minisign'):
    root = root.resolve(strict=True)
    if not re.fullmatch(r'[0-9]+\.[0-9]+\.[0-9]+(?:[-+][a-zA-Z0-9.-]+)?', version):
        raise ValueError('invalid version')
    secret_key = secret_key.resolve(strict=True)
    if secret_key.is_relative_to(root):
        raise ValueError('key must be outside package')
    if any((root / name).exists() or (root / name).is_symlink() for name in (MANIFEST, SIGNATURE)):
        raise ValueError('signature output must be fresh')
    value = {'schemaVersion': 1, 'package': 'chrono-protocol', 'version': version, 'files': inventory(root)}
    data = (json.dumps(value, sort_keys=True, indent=2) + '\n').encode()
    manifest_created = signature_created = False
    try:
        # Exclusive creation also closes the freshness-check/create window.
        with (root / MANIFEST).open('xb') as output:
            manifest_created = True
            output.write(data)
        with tempfile.TemporaryDirectory(prefix='chrono-signature-sign-') as directory:
            snapshot = Path(directory)
            (snapshot / MANIFEST).write_bytes(data)
            # Only the constructed bytes may be signed with the caller's key;
            # the package manifest remains untrusted mutable input.
            subprocess.run([executable, '-S', '-s', str(secret_key), '-m', str(snapshot / MANIFEST),
                            '-x', str(snapshot / SIGNATURE), '-t', 'chrono-protocol artifact manifest'], check=True)
            signature = read_regular(snapshot, SIGNATURE)
        if inventory(root) != value['files'] or read_regular(root, MANIFEST) != data:
            raise ValueError('artifact/manifest changed during signing')
        if (root / SIGNATURE).exists() or (root / SIGNATURE).is_symlink():
            raise ValueError('signature output changed during signing')
        with (root / SIGNATURE).open('xb') as output:
            signature_created = True
            output.write(signature)
        if (inventory(root) != value['files'] or read_regular(root, MANIFEST) != data
                or read_regular(root, SIGNATURE) != signature):
            raise ValueError('artifact/manifest/signature changed during signing')
    except BaseException:
        for name, created in ((SIGNATURE, signature_created), (MANIFEST, manifest_created)):
            if created:
                (root / name).unlink(missing_ok=True)
        raise
    return value


def verify(root, trusted_key, executable='minisign', expected_version=None):
    root = root.resolve(strict=True)
    trusted_key = trusted_key.resolve(strict=True)
    if trusted_key.is_relative_to(root):
        raise ValueError('trusted key must be pinned outside the artifact')
    # Refuse symlinks/nonregular files before passing the inputs to minisign.
    data = read_regular(root, MANIFEST)
    signature = read_regular(root, SIGNATURE)
    # Verify the exact bytes parsed below, never a mutable payload path that a
    # concurrent writer could swap between read_regular() and minisign's open().
    with tempfile.TemporaryDirectory(prefix='chrono-signature-verify-') as directory:
        snapshot = Path(directory)
        (snapshot / MANIFEST).write_bytes(data)
        (snapshot / SIGNATURE).write_bytes(signature)
        subprocess.run([executable, '-V', '-p', str(trusted_key), '-m', str(snapshot / MANIFEST),
                        '-x', str(snapshot / SIGNATURE), '-q'], check=True)
    if read_regular(root, MANIFEST) != data or read_regular(root, SIGNATURE) != signature:
        raise ValueError('package manifest/signature changed during verification')
    value = json.loads(data)
    if (set(value) != {'schemaVersion', 'package', 'version', 'files'} or value['schemaVersion'] != 1
            or value['package'] != 'chrono-protocol' or not isinstance(value['files'], dict)
            or (expected_version is not None and value['version'] != expected_version)):
        raise ValueError('invalid package manifest/version')
    for name in value['files']:
        relative_name(name)
    if inventory(root) != value['files']:
        raise ValueError('package membership or content changed')
    return value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('operation', choices=['sign', 'verify'])
    parser.add_argument('package', type=Path)
    parser.add_argument('--version', required=True)
    parser.add_argument('--public-key', type=Path)
    parser.add_argument('--minisign', default='minisign')
    args = parser.parse_args()
    if args.operation == 'sign':
        key = os.environ.get('CHRONO_SIGNING_KEY_FILE')
        if not key:
            raise ValueError('CHRONO_SIGNING_KEY_FILE must reference an external signing key')
        value = sign(args.package, args.version, Path(key), args.minisign)
    else:
        if not args.public_key:
            raise ValueError('externally pinned --public-key required')
        value = verify(args.package, args.public_key, args.minisign, args.version)
    print(json.dumps({'signedManifestVerified': args.operation == 'verify', 'files': len(value['files']), 'published': False}))


if __name__ == '__main__':
    main()
