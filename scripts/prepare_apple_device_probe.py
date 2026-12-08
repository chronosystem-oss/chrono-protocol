#!/usr/bin/env python3
#
# chrono-protocol
# prepare_apple_device_probe.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Prepare an isolated physical-device dummy app; does not build/install/launch."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import uuid


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', type=Path, required=True)
    parser.add_argument('--team', required=True)
    args = parser.parse_args()
    if not re.fullmatch(r'[A-Z0-9]{10}', args.team):
        parser.error('Explicit Apple development team required')
    root = Path(__file__).resolve().parents[1]
    candidate = args.candidate.resolve(strict=True)
    receipt = candidate / 'receipt.json'
    inputs = json.loads(receipt.read_text())['files']
    for name, expected in inputs.items():
        path = candidate / name
        if path.is_symlink() or not path.resolve().is_relative_to(candidate):
            raise ValueError('Unsafe candidate input')
        if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
            raise ValueError('Candidate input changed')
    run = uuid.uuid4().hex
    output = root / '.cache/physical-apple' / run
    output.mkdir(parents=True, mode=0o700)
    for name in ('Probe.swift', 'Conversation.swift'):
        shutil.copyfile(root / 'tests/apple-device' / name, output / name)
    bundle = 'jp.co.chrono.protocol.probe.r' + run
    spec = f'''name: ChronoDeviceProbe
options:
  deploymentTarget:
    iOS: "17.0"
settings:
  base:
    DEVELOPMENT_TEAM: {args.team}
    CODE_SIGN_STYLE: Automatic
    SWIFT_VERSION: "6.0"
targets:
  ChronoDeviceProbe:
    type: application
    platform: iOS
    sources:
      - Probe.swift
      - Conversation.swift
    info:
      path: Info.plist
      properties:
        ProbeRunID: "{run}"
        UILaunchScreen: {{}}
    settings:
      base:
        PRODUCT_BUNDLE_IDENTIFIER: {bundle}
        INFOPLIST_KEY_CFBundleDisplayName: Chrono E2EE Probe
        TARGETED_DEVICE_FAMILY: "1"
        HEADER_SEARCH_PATHS:
          - "$(inherited)"
          - "$(BUILT_PRODUCTS_DIR)/include/ChronoMLS"
          - "$(BUILT_PRODUCTS_DIR)/include/ChronoMedia"
        OTHER_LDFLAGS: ["$(inherited)", "-liconv", "-lresolv"]
    dependencies:
      - framework: {json.dumps(str(candidate / 'ChronoMLS.xcframework'))}
        embed: false
      - framework: {json.dumps(str(candidate / 'ChronoMedia.xcframework'))}
        embed: false
      - sdk: Security.framework
      - sdk: CoreFoundation.framework
'''
    (output / 'project.yml').write_text(spec)
    (output / 'inputs.json').write_text(json.dumps({
        'runID': run, 'bundleID': bundle,
        'candidateReceiptSHA256': hashlib.sha256(receipt.read_bytes()).hexdigest(),
        'probeSourceSHA256': hashlib.sha256((output / 'Probe.swift').read_bytes()).hexdigest(),
        'conversationSourceSHA256': hashlib.sha256((output / 'Conversation.swift').read_bytes()).hexdigest(),
        'generatorSHA256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'projectSpecSHA256': hashlib.sha256(spec.encode()).hexdigest(),
        'purpose': 'Isolated physical SDK smoke; no existing application accounts or network IO',
    }, indent=2) + '\n')
    with (output / 'generate.log').open('x') as log:
        subprocess.run(['xcodegen', 'generate', '--spec', str(output / 'project.yml')],
                       stdout=log, stderr=subprocess.STDOUT, check=True)
    print(output)


if __name__ == '__main__':
    main()
