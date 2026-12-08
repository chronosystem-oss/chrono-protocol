#!/usr/bin/env python3
#
# chrono-protocol
# test_signed_packages.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Verify real candidate payloads with a disposable key, never a release signature."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import uuid
from sign_package import sign, verify


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--apple', type=Path, required=True, help='generated SPM package')
    parser.add_argument('--android', type=Path, required=True, help='local Maven repository')
    parser.add_argument('--web', type=Path, required=True, help='npm tarball')
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    output = root / '.cache/signed-package-tests' / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    shutil.copytree(args.apple, output / 'apple', ignore=shutil.ignore_patterns('.swiftpm', '.build'))
    shutil.copytree(args.android, output / 'android')
    (output / 'web').mkdir(); shutil.copyfile(args.web, output / 'web' / args.web.name)
    records = {}
    with tempfile.TemporaryDirectory(prefix='chrono-disposable-signing-') as temp:
        secret = Path(temp) / 'dummy.key'; public = Path(temp) / 'dummy.pub'
        subprocess.run(['minisign', '-G', '-W', '-s', str(secret), '-p', str(public)],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for platform in ('apple','android','web'):
            package = output / platform
            sign(package, '1.0.0-rc.1', secret)
            result = verify(package, public, expected_version='1.0.0-rc.1')
            extra = package / 'unexpected-file'; extra.write_bytes(b'public dummy tamper')
            rejected = False
            try: verify(package, public, expected_version='1.0.0-rc.1')
            except ValueError: rejected = True
            finally: extra.unlink()
            if not rejected: raise ValueError('package tamper not rejected')
            verify(package, public, expected_version='1.0.0-rc.1')
            records[platform] = {'signedAndVerified': True, 'addedFileRejected': True,
                'files':len(result['files']), 'manifestSHA256': hashlib.sha256((package/'ARTIFACTS.json').read_bytes()).hexdigest()}
        # Public dummy key allows later verification; private dummy key is destroyed.
        shutil.copyfile(public, output / 'disposable-test-only.pub')
    (output / 'receipt.json').write_text(json.dumps({'platforms': records,
        'signatureType':'disposable-test-only', 'releaseKeyUsed':False, 'published':False},indent=2)+'\n')
    print(output)


if __name__ == '__main__':
    main()
