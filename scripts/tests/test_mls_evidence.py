#!/usr/bin/env python3
#
# chrono-protocol
# test_mls_evidence.py
#
# Created by Kimiharu Miyakoshi on 2026/12/23.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""An empty, partial or failed run must never be recorded as evidence."""
import importlib.util
import json
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location(
    'mls_evidence', Path(__file__).resolve().parents[1] / 'collect_mls_evidence.py')
evidence = importlib.util.module_from_spec(spec)
spec.loader.exec_module(evidence)


def output(cases, state='ok', passed=0, failed=0, ignored=0):
    lines = ['test {} ... {}'.format(name, verdict) for name, verdict in cases]
    return '\n'.join(lines + ['', 'test result: {}. {} passed; {} failed; {} ignored; 0 measured'.format(
        state, passed, failed, ignored)])


class MlsEvidenceTests(unittest.TestCase):
    def test_only_the_complete_expected_set_passes(self):
        evidence.require_passed(output([('a', 'ok'), ('b', 'ok')], passed=2), ['a', 'b'])
        for bad in [output([]), output([('a', 'ok')], passed=1), output([('a', 'ok'), ('c', 'ok')], passed=2),
                    output([('a', 'ok'), ('b', 'ignored')], passed=1, ignored=1),
                    output([('a', 'ok'), ('b', 'FAILED')], 'FAILED', 1, 1), 'no summary']:
            with self.assertRaises(ValueError):
                evidence.require_passed(bad, ['a', 'b'])

    def test_a_changed_vector_must_fail_every_case(self):
        evidence.require_failed(output([('a', 'FAILED'), ('b', 'FAILED')], 'FAILED', 0, 2), ['a', 'b'])
        for bad in [output([('a', 'ok'), ('b', 'ok')], passed=2),
                    output([('a', 'FAILED'), ('b', 'ok')], 'FAILED', 1, 1)]:
            with self.assertRaises(ValueError):
                evidence.require_failed(bad, ['a', 'b'])

    def test_change_touches_one_digit_of_a_checked_suite(self):
        entries = [{'cipher_suite': 7, 'value': 'aa'}, {'cipher_suite': 1, 'value': 'a0'}]
        changed = json.loads(evidence.change_one_digit(json.dumps(entries), 'value'))
        self.assertEqual(changed, [entries[0], {'cipher_suite': 1, 'value': 'a1'}])

    def test_vectors_are_pinned_by_commit_and_hash(self):
        manifest = json.loads((evidence.CONFORMANCE / 'official-vectors.json').read_text())
        self.assertEqual(len(manifest['sources'][0]['files']), 16)
        for source in manifest['sources']:
            self.assertRegex(source['commit'], r'^[0-9a-f]{40}$')
            for digest in source['files'].values():
                self.assertRegex(digest, r'^[0-9a-f]{64}$')


if __name__ == '__main__':
    unittest.main()
