#!/usr/bin/env python3
#
# chrono-protocol
# test_apple_physical_probe.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Run an already-built dummy SDK probe on two explicitly authorized iPhones."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import subprocess
import time
import uuid


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--prepared', type=Path, required=True)
    parser.add_argument('--phone-a', required=True)
    parser.add_argument('--phone-b', required=True)
    parser.add_argument('--mode', choices=('smoke', 'conversation', 'cross'), required=True)
    args = parser.parse_args()
    if args.phone_a == args.phone_b or not os.environ.get('DEVELOPER_DIR'):
        parser.error('Two distinct explicitly authorized devices and full DEVELOPER_DIR required')
    root = Path(__file__).resolve().parents[1]
    prepared = args.prepared.resolve(strict=True)
    if not prepared.is_relative_to(root / '.cache/physical-apple'):
        parser.error('Use this repository private prepared probe directory')
    inputs = json.loads((prepared / 'inputs.json').read_text())
    for file, key in [('Probe.swift', 'probeSourceSHA256'), ('Conversation.swift', 'conversationSourceSHA256')]:
        if hashlib.sha256((prepared / file).read_bytes()).hexdigest() != inputs[key]:
            raise ValueError('Prepared source changed')
    app = prepared / 'DerivedData/Build/Products/Release-iphoneos/ChronoDeviceProbe.app'
    info = plistlib.loads((app / 'Info.plist').read_bytes())
    bundle, run = inputs['bundleID'], inputs['runID']
    if info['CFBundleIdentifier'] != bundle or info['ProbeRunID'] != run:
        raise ValueError('Built app identity mismatch')
    subprocess.run(['codesign', '--verify', '--strict', str(app)], check=True, capture_output=True)
    output = prepared / ('physical-' + args.mode + '-' + uuid.uuid4().hex)
    output.mkdir(mode=0o700)
    report = {'mode': args.mode, 'runID': run, 'passed': False, 'networkUsed': False,
              'executableSHA256': hashlib.sha256((app / 'ChronoDeviceProbe').read_bytes()).hexdigest(),
              'publicPackets': [], 'phones': {}}
    installed = []

    def call(label, device, name, arguments, required=True):
        directory = output / label; directory.mkdir(exist_ok=True, mode=0o700)
        path = directory / (name + '-' + str(time.monotonic_ns()) + '.json')
        command = (['xcrun', 'devicectl', *arguments[:3], '--device', device, '--json-output', str(path), *arguments[3:]]
                   if arguments[:3] == ['device', 'process', 'launch'] else
                   ['xcrun', 'devicectl', *arguments, '--device', device, '--json-output', str(path)])
        result = subprocess.run(command,
                                capture_output=True, text=True, timeout=45)
        path.with_suffix('.log').write_text(result.stdout + result.stderr)
        if required:
            result.check_returncode()
        return json.loads(path.read_text()).get('result') if result.returncode == 0 else None

    def apps(label, device):
        return call(label, device, 'apps', ['device', 'info', 'apps'])['apps']

    def copy_from(label, device, filename):
        destination = output / label / filename
        deadline = time.monotonic() + 60
        while time.monotonic() < deadline:
            result = call(label, device, 'copy', ['device', 'copy', 'from', '--domain-type', 'appDataContainer',
                          '--domain-identifier', bundle, '--source', 'tmp/' + filename,
                          '--destination', str(destination)], required=False)
            if result is not None:
                return destination
            time.sleep(0.2)
        raise TimeoutError('Actual device output unavailable')

    def transfer(sender, recipient, filename, keys):
        sl, sd = sender; rl, rd = recipient
        source = copy_from(sl, sd, filename)
        data = source.read_bytes()
        if len(data) >= 1024 * 1024:
            raise ValueError('Public packet bound exceeded')
        packet = json.loads(data)
        if set(packet) != set(keys) or any(not isinstance(v, list) or not v or
                any(type(n) is not int or n < 0 or n > 255 for n in v) for v in packet.values()):
            raise ValueError('Public-only packet allowlist mismatch')
        call(rl, rd, 'relay', ['device', 'copy', 'to', '--domain-type', 'appDataContainer',
             '--domain-identifier', bundle, '--source', str(source), '--destination', 'tmp/' + filename])
        report['publicPackets'].append({'name': filename, 'bytes': len(data),
                                        'sha256': hashlib.sha256(data).hexdigest()})

    phones = [('phone-a', args.phone_a), ('phone-b', args.phone_b)]
    try:
        for label, device in phones:
            details = call(label, device, 'details', ['device', 'info', 'details'])
            hardware = details['hardwareProperties']
            if hardware['reality'] != 'physical' or hardware['platform'] != 'iOS':
                raise ValueError('Actual physical iOS device required')
            if any(a['bundleIdentifier'] == bundle for a in apps(label, device)):
                raise ValueError('Refuse to replace an existing app')
            report['phones'][label] = {'osVersion': details['deviceProperties']['osVersionNumber'],
                                       'model': hardware['productType']}
            call(label, device, 'install', ['device', 'install', 'app', str(app)])
            installed.append((label, device))
        for label, device in reversed(phones):
            mode = [] if args.mode == 'smoke' else ['--mls-conversation'] if args.mode == 'conversation' else ['--cross-' + label[-1]]
            call(label, device, 'launch', ['device', 'process', 'launch', bundle, '--', *mode])
        if args.mode == 'cross':
            transfer(phones[1], phones[0], 'hello-b.json', ['public_key', 'key_package'])
            transfer(phones[0], phones[1], 'welcome-a.json', ['public_key', 'welcome'])
            transfer(phones[0], phones[1], 'message-a.json', ['wire'])
            transfer(phones[1], phones[0], 'reply-b.json', ['wire'])
            ack = output / 'finish.txt'; ack.write_text('public-relay-complete')
            for label, device in phones:
                call(label, device, 'finish', ['device', 'copy', 'to', '--domain-type', 'appDataContainer',
                     '--domain-identifier', bundle, '--source', str(ack), '--destination', 'tmp/finish-' + label[-1] + '.txt'])
        for label, device in phones:
            result = json.loads(copy_from(label, device, 'result.json').read_text())
            expected = ({'cross-device-' + label[-1], 'pinned-mls-handshake', 'bound-ciphertext-relay'}
                        if args.mode == 'cross' else {'mls-encrypted-reply', 'mls-replay-rejected'}
                        if args.mode == 'conversation' else {'mls-separate-state', 'media-seal-open-4MiB', 'real-file-protection'})
            if (result.get('passed') is not True or result.get('runID') != run or
                    result.get('physicalDevice') is not True or not expected.issubset(result.get('checks', []))):
                raise ValueError('Actual device acceptance failed')
            report['phones'][label]['result'] = result
        for label, device in installed:
            call(label, device, 'uninstall', ['device', 'uninstall', 'app', bundle])
            if any(a['bundleIdentifier'] == bundle for a in apps(label, device)):
                raise ValueError('Exact installed app still present')
            report['phones'][label]['exactOwnedAppRemoved'] = True
        report['passed'] = True
    except BaseException as error:
        report['errorType'] = type(error).__name__
        raise
    finally:
        (output / 'receipt.json').write_text(json.dumps(report, indent=2) + '\n')
        print('Physical ' + args.mode + ' acceptance: ' + ('passed' if report['passed'] else 'FAILED'))
        print(output / 'receipt.json')


if __name__ == '__main__':
    main()
