#!/usr/bin/env python3
#
# chrono-protocol
# build_web_package.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Build a local worker-only WASM/npm candidate, preserving distribution notices."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import uuid
from runtime_notices import copy_distribution_notices
from export_public_source import copy_public_subtree, public_inputs
from package_docs import prepare_package_docs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--notices', required=True, type=Path)
    parser.add_argument('--wasm-bindgen', default='wasm-bindgen')
    parser.add_argument('--npm', default='npm')
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    output = root / '.cache/web-packages' / uuid.uuid4().hex
    output.mkdir(parents=True, mode=0o700)
    package = output / 'package'; package.mkdir()
    env = os.environ.copy()
    target = root / '.cache/package-target'
    env['CARGO_TARGET_DIR'] = str(target)
    # Read the repository pin instead of silently retaining an older compiler.
    pins = re.findall(r'^channel\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"',
                      (root / 'rust-toolchain.toml').read_text(), re.MULTILINE)
    if len(pins) != 1:
        raise ValueError('one exact repository Rust toolchain pin required')
    env['RUSTUP_TOOLCHAIN'] = pins[0]
    version = subprocess.check_output([args.wasm_bindgen, '--version'], text=True).strip()
    if version != 'wasm-bindgen 0.2.129':
        raise ValueError('exact wasm-bindgen 0.2.129 required')
    with (output / 'build.log').open('w') as log:
        subprocess.run(['cargo', 'build', '--release', '--locked', '--target', 'wasm32-unknown-unknown',
                        '--manifest-path', str(root / 'core/e2ee-mls/Cargo.toml'), '-p', 'chrono-protocol-web'],
                       cwd=root, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
    subprocess.run([args.wasm_bindgen, str(target / 'wasm32-unknown-unknown/release/chrono_protocol_web.wasm'),
                    '--target', 'web', '--out-dir', str(package / 'wasm')], check=True)
    copy_public_subtree(root, 'packages/web/src', package / 'src')
    source_inputs = public_inputs(root)
    for name in ('package.json','package-lock.json','README.md'):
        (package / name).write_bytes(source_inputs['packages/web/' + name])
    for name in ('LICENSE', 'LICENSE-SCOPE.md', 'THIRD-PARTY.md'):
        (package / name).write_bytes(source_inputs[name])
    documentation = prepare_package_docs(root, 'packages/web', package, json.loads(source_inputs['packages/web/package.json'])['version'])
    proof = copy_distribution_notices(root, args.notices, package / 'notices')
    # Ship exact reviewed JS crypto dependencies rather than resolving a future
    # transitive version in the consuming application. No install scripts run.
    subprocess.run([args.npm, 'ci', '--omit=dev', '--ignore-scripts', '--no-audit'],
                   cwd=package, env=env, stdout=subprocess.DEVNULL, check=True)
    js_notices = package / 'notices/javascript'; js_notices.mkdir()
    js_dependencies = {}
    for name in ('libsodium-wrappers-sumo', 'libsodium-sumo'):
        source = package / 'node_modules' / name
        metadata = json.loads((source / 'package.json').read_text())
        if metadata['version'] != '0.8.4':
            raise ValueError('unexpected JS sodium dependency version')
        license_file = source / 'LICENSE'
        if not license_file.is_file():
            raise ValueError('JS dependency license missing')
        shutil.copyfile(license_file, js_notices / (name + '-LICENSE'))
        js_dependencies[name] = {'version': metadata['version'],
            'licenseSHA256': hashlib.sha256(license_file.read_bytes()).hexdigest()}
    (js_notices / 'dependencies.json').write_text(json.dumps(js_dependencies, indent=2)+'\n')
    packed = subprocess.check_output([args.npm, 'pack', '--json', '--ignore-scripts',
        '--pack-destination', str(output)], cwd=package, env=env, text=True)
    records = json.loads(packed)
    if len(records) != 1:
        raise ValueError('one npm artifact required')
    artifact = output / records[0]['filename']
    receipt = {'package': str(package), 'artifact': str(artifact), 'sha256': hashlib.sha256(artifact.read_bytes()).hexdigest(),
               'wasmBindgen': version, 'distributionNotices': proof, 'published': False, 'signed': False,
               'javascriptCrypto': js_dependencies, 'packageDocumentation': documentation,
               'scope': 'Worker-only MLS, STMEDIA1 attachments and owner-scoped encrypted IndexedDB vault; application admission and rollback anchor remain host responsibilities'}
    (output / 'receipt.json').write_text(json.dumps(receipt, indent=2)+'\n')
    print(output)


if __name__ == '__main__':
    main()
