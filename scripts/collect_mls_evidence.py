#!/usr/bin/env python3
#
# chrono-protocol
# collect_mls_evidence.py
#
# Created by Kimiharu Miyakoshi on 2026/12/23.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Collect logs that chrono-protocol speaks MLS (RFC 9420) and scales to 10,000 members.

  official-vectors  The MLS working group's test vectors, read by the test code of the exact
                    openmls release the SDK locks, over the SDK's vendored crates.
  changed-vectors   The same tests must fail when one digit of a vector is changed.
  interop           SDK, unmodified OpenMLS 0.10.0 and mls-rs in one group (suite 0x0010).
  default-group     The largest group of the default build: all 1,000 members take part.
  large-group       One 10,000-member roster group (cargo feature large-roster).

Builds run first and side by side, so that no build disturbs the timed large group.
Zero, missing or unexpected test cases never count as success. The vectors are downloaded
once from a fixed commit and checked by SHA-256. This is evidence of conformance and
interoperability; it is not a security proof or an independent audit.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import time
import urllib.request
import uuid

ROOT = Path(__file__).resolve().parents[1]
CONFORMANCE = ROOT / 'tests/mls-conformance'
OPENMLS = 'openmls-0.9.2'
# The vendored provider's RFC 9420 suites; the KATs skip vectors of the other suites.
SUITES = (1, 2, 3)
VENDORED = {'openmls_traits': 'openmls_traits', 'openmls_rust_crypto': 'openmls_rust_crypto',
            'openmls_basic_credential': 'basic_credential', 'openmls_memory_storage': 'memory_storage',
            'ed25519-dalek': 'ed25519_dalek', 'curve25519-dalek': 'curve25519_dalek'}
X25519 = '_rustcrypto_MLS_128_DHKEMX25519_AES128GCM_SHA256_Ed25519'
OFFICIAL_CASES = [
    'binary_tree::array_representation::kat_treemath::read_test_vectors_tm',
    'ciphersuite::tests_and_kats::kat_crypto_basics::read_test_vectors',
    'group::mls_group::tests_and_kats::kats::passive_client::test_read_vectors',
    'group::mls_group::tests_and_kats::kats::welcome::test_read_vectors',
    'group::tests_and_kats::kats::messages::read_test_vectors_messages',
    'group::tests_and_kats::kats::transcript_hashes::read_test_vectors_transcript',
    'kat_vl::read_test_vectors_deserialize',
    'schedule::tests_and_kats::kats::key_schedule::read_test_vectors_key_schedule' + X25519,
    'schedule::tests_and_kats::kats::psk_secret::read_test_vectors_ps' + X25519,
    'tree::tests_and_kats::kats::kat_message_protection::read_test_vectors_mp' + X25519,
    'tree::tests_and_kats::kats::secret_tree::read_test_vectors_st' + X25519,
    'treesync::tests_and_kats::kats::kat_tree_operations::read_test_vectors_tree_operations' + X25519,
    'treesync::tests_and_kats::kats::kat_tree_validation::read_test_vectors_tree_validation' + X25519,
    'treesync::tests_and_kats::kats::kat_treekem::read_test_vectors_treekem',
]
# These KATs read their file when they run, the others when they are compiled.
CHANGED = {
    'group::mls_group::tests_and_kats::kats::passive_client::test_read_vectors':
        ('passive-client-welcome.json', 'initial_epoch_authenticator'),
    'group::mls_group::tests_and_kats::kats::welcome::test_read_vectors':
        ('welcome.json', 'welcome'),
    'group::tests_and_kats::kats::transcript_hashes::read_test_vectors_transcript':
        ('transcript-hashes.json', 'confirmed_transcript_hash_after'),
}
INTEROP_CASES = ['a_welcome_or_commit_changed_in_one_byte_is_refused', 'chrono_creates_and_the_others_join',
                 'mls_rs_creates_and_the_others_join', 'upstream_openmls_creates_and_the_others_join']
LARGE_CASES = ['ten_thousand_members_share_one_group']
DEFAULT_CASES = ['everybody_in_the_largest_default_group_takes_part']


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def results(output):
    """Test names by outcome. With --nocapture a test's own output may precede its verdict."""
    names = re.findall(r'^test (\S+) \.\.\.', output, re.M)
    totals = re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;', output, re.M)
    if len(totals) != 1:
        raise ValueError('expected exactly one test summary')
    state, passed, failed, ignored = totals[0]
    return set(names), state, int(passed), int(failed), int(ignored)


def require_passed(output, expected):
    names, state, passed, failed, ignored = results(output)
    if names != set(expected) or (state, passed, failed, ignored) != ('ok', len(expected), 0, 0):
        raise ValueError('missing, skipped, failed or unexpected cases')


def require_failed(output, expected):
    names, state, passed, failed, ignored = results(output)
    if names != set(expected) or (state, passed, failed, ignored) != ('FAILED', 0, len(expected), 0):
        raise ValueError('a changed vector was accepted')


def change_one_digit(text, field):
    """Changes the last hex digit of `field` in the first entry of a supported suite."""
    entries = json.loads(text)
    entry = next(item for item in entries if item['cipher_suite'] in SUITES)
    value = entry[field]
    entry[field] = value[:-1] + ('0' if value[-1] != '0' else '1')
    return json.dumps(entries)


def fetch_vectors(manifest, folder):
    folder.mkdir(parents=True, exist_ok=True)
    for source in manifest['sources']:
        for name, digest in source['files'].items():
            path = folder / name
            if path.is_file() and sha256(path.read_bytes()) == digest:
                continue
            url = '{}/{}/{}'.format(source['raw'], source['commit'], source['folder'] + '/' + name)
            with urllib.request.urlopen(url, timeout=60) as response:
                data = response.read()
            if sha256(data) != digest:
                raise ValueError('test vector differs from its pinned hash: ' + name)
            path.write_bytes(data)


def locked_checksum(lock, name, version):
    match = re.search(r'name = "{}"\nversion = "{}"\nsource = "[^"]+"\nchecksum = "([0-9a-f]+)"'.format(
        re.escape(name), re.escape(version)), lock)
    return match[1]


def prepare_openmls(folder, vectors):
    """The locked openmls crate with its source unmodified. Added: the vectors, the SDK's
    [patch] and the self dev-dependency that publishing strips but its own tests need."""
    subprocess.run(['cargo', 'fetch', '--locked', '--manifest-path', str(ROOT / 'core/e2ee-mls/Cargo.toml')],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    home = Path(os.environ.get('CARGO_HOME', Path.home() / '.cargo'))
    archive = next(home.glob('registry/cache/*/' + OPENMLS + '.crate'))
    data = archive.read_bytes()
    lock = (ROOT / 'core/e2ee-mls/Cargo.lock').read_text()
    if sha256(data) != locked_checksum(lock, 'openmls', '0.9.2'):
        raise ValueError('openmls archive differs from the SDK lock file')
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir(parents=True)
    with tarfile.open(archive) as tar:
        tar.extractall(folder, filter='data')
    package = folder / OPENMLS
    patches = ['', '[dev-dependencies.openmls]', 'path = "."', 'features = ["test-utils"]',
               '', '[workspace]', '', '[patch.crates-io]']
    patches += ['{} = {{ path = {} }}'.format(name, json.dumps(str(ROOT / 'core/e2ee-mls/vendor' / path)))
                for name, path in VENDORED.items()]
    with (package / 'Cargo.toml').open('a') as manifest:
        manifest.write('\n'.join(patches) + '\n')
    shutil.copy(CONFORMANCE / 'official-vectors.lock', package / 'Cargo.lock')
    shutil.copytree(vectors, package / 'test_vectors')
    return package


class Evidence:
    def __init__(self, output):
        self.output = output
        output.mkdir(parents=True)

    def clean(self, text):
        return text.replace(str(ROOT), '<repo>').replace(str(Path.home()), '~')

    def run(self, name, command, cwd=ROOT, check=True, append=False):
        started = time.monotonic()
        run = subprocess.run(command, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        shown = '$ ' + ' '.join(str(part) for part in command)
        text = self.clean('{}\n{}exit={} seconds={:.1f}\n'.format(
            shown, run.stdout, run.returncode, time.monotonic() - started))
        with (self.output / (name + '.log')).open('a' if append else 'w') as log:
            log.write(text)
        if check and run.returncode:
            print(text)
            raise SystemExit(name + ' failed')
        return run.stdout


def test_binary(output):
    return re.findall(r'Executable .*\((.+)\)$', output, re.M)[-1]


def official(evidence, package, binary, manifest):
    output = evidence.run('official-vectors', [binary, '--exact', *OFFICIAL_CASES], cwd=package)
    require_passed(output, OFFICIAL_CASES)
    counts = {}
    for name in manifest['sources'][0]['files']:
        entries = json.loads((package / 'test_vectors' / name).read_text())
        checked = [e for e in entries if not isinstance(e, dict) or e.get('cipher_suite', SUITES[0]) in SUITES]
        counts[name] = {'vectors': len(entries), 'inSupportedSuites': len(checked)}
    return {'casesPassed': len(OFFICIAL_CASES), 'suites': ['0x%04x' % suite for suite in SUITES], 'files': counts}


def changed(evidence, package, binary, folder):
    if folder.exists():
        shutil.rmtree(folder)
    shutil.copytree(package / 'test_vectors', folder / 'test_vectors')
    for name, field in CHANGED.values():
        path = folder / 'test_vectors' / name
        path.write_text(change_one_digit(path.read_text(), field))
    output = evidence.run('changed-vectors', [binary, '--exact', *CHANGED], cwd=folder, check=False)
    require_failed(output, CHANGED)
    # The log would otherwise carry whole decoded test structures.
    log = evidence.output / 'changed-vectors.log'
    log.write_text('\n'.join(line[:300] for line in log.read_text().splitlines()
                             if re.match(r'(\$|test |exit=|thread |assertion|running)', line)) + '\n')
    return {'casesRefused': len(CHANGED), 'changedFields': {name: field for name, field in CHANGED.values()}}


def interop(evidence, command):
    output = evidence.run('interop', [*command, '--', '--nocapture', '--test-threads=1'])
    require_passed(output, INTEROP_CASES)
    return {'casesPassed': len(INTEROP_CASES), 'suite': '0x0010',
            'peers': ['openmls 0.10.0 (unmodified, libcrux)', 'mls-rs 0.58.2']}


def large_group(evidence, command):
    output = evidence.run('large-group', [*command, '--', '--nocapture'])
    require_passed(output, LARGE_CASES)
    if 'large-group result=ok' not in output:
        raise ValueError('large group did not finish')
    joined = re.search(r'joined=(\d+) epoch=(\d+)', output)
    return {'casesPassed': 1, 'members': 10000, 'membersThatJoinedAndDecrypted': int(joined[1])}


def default_group(evidence, command):
    output = evidence.run('default-group', [*command, '--', '--ignored', '--nocapture'])
    require_passed(output, DEFAULT_CASES)
    if 'large-group result=ok' not in output:
        raise ValueError('default group did not finish')
    commit = re.search(r'commit-bytes=(\d+) welcome-bytes=(\d+)', output)
    return {'casesPassed': 1, 'members': 1000,
            'membersThatJoinedAndDecrypted': int(re.search(r'joined=(\d+)', output)[1]),
            'commitBytes': int(commit[1]), 'welcomeBytes': int(commit[2])}


def text_of(*command):
    return subprocess.check_output(command, cwd=ROOT, text=True).strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--skip-large-group', action='store_true', help='leave out the 10,000-member group')
    options = parser.parse_args()
    manifest = json.loads((CONFORMANCE / 'official-vectors.json').read_text())
    cache = ROOT / '.cache/mls-evidence'
    evidence = Evidence(cache / uuid.uuid4().hex)
    vectors = ROOT / '.cache/mls-vectors'
    fetch_vectors(manifest, vectors)
    package = prepare_openmls(cache / 'openmls', vectors)

    openmls_test = ['cargo', 'test', '--release', '--locked', '--lib', '--features', 'test-utils',
                    '--target-dir', str(cache / 'target-openmls')]
    interop_test = ['cargo', 'test', '--release', '--locked', '--manifest-path',
                    'tests/mls-conformance/Cargo.toml', '--target-dir', str(cache / 'target-interop'),
                    '--test', 'interop']
    large_test = ['cargo', 'test', '--release', '--locked', '--manifest-path', 'core/e2ee-mls/Cargo.toml',
                  '--features', 'large-roster', '--target-dir', str(cache / 'target-large'),
                  '--test', 'large_group']
    default_test = ['cargo', 'test', '--release', '--locked', '--manifest-path', 'core/e2ee-mls/Cargo.toml',
                    '--target-dir', str(cache / 'target-default'), '--test', 'thousand_members']
    with ThreadPoolExecutor() as pool:
        builds = [pool.submit(evidence.run, 'build-openmls', [*openmls_test, '--no-run'], package),
                  pool.submit(evidence.run, 'build-interop', [*interop_test, '--no-run']),
                  pool.submit(evidence.run, 'build-default-group', [*default_test, '--no-run'])]
        if not options.skip_large_group:
            builds.append(pool.submit(evidence.run, 'build-large-group', [*large_test, '--no-run']))
        binary = test_binary(builds[0].result())
        for build in builds:
            build.result()

    checks = {'officialVectors': official(evidence, package, binary, manifest),
              'changedVectors': changed(evidence, package, binary, cache / 'changed'),
              'interop': interop(evidence, interop_test),
              'defaultGroup': default_group(evidence, default_test)}
    if not options.skip_large_group:
        checks['largeGroup'] = large_group(evidence, large_test)
    summary = {
        'schemaVersion': 1,
        'date': datetime.date.today().isoformat(),
        'commit': text_of('git', 'rev-parse', 'HEAD'),
        'uncommittedChanges': bool(text_of('git', 'status', '--porcelain')),
        'compiler': text_of('rustc', '--version'),
        'host': re.search(r'^host: (\S+)$', text_of('rustc', '-vV'), re.M)[1],
        'vectorSources': [{'repository': s['repository'], 'commit': s['commit']} for s in manifest['sources']],
        'checks': checks,
        'logSHA256': {path.name: sha256(path.read_bytes()) for path in sorted(evidence.output.glob('*.log'))},
        'independentAudit': False,
        'securityProof': False,
    }
    (evidence.output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary, indent=2))
    print('logs: ' + str(evidence.output))


if __name__ == '__main__':
    main()
