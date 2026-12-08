#!/usr/bin/env python3
#
# chrono-protocol
# test_dalek.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Run aarch64-only patched Dalek regressions; zero cases never count as success."""
import json
import os
from pathlib import Path
import re
import subprocess
import uuid


def checked_cases(output, expected):
    actual = set(re.findall(r'^test (\S+) \.\.\. ok$', output, re.M))
    results = re.findall(r'^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', output, re.M)
    if actual != set(expected) or results != [(str(len(expected)), '0', '0')]:
        raise ValueError('missing, skipped or unexpected regression cases')


def main():
    root = Path(__file__).resolve().parents[1]
    version = subprocess.check_output(['rustc', '-vV'], text=True)
    host = re.search(r'^host: (\S+)$', version, re.M)[1]
    if not host.startswith('aarch64-'):
        raise ValueError('native aarch64 host required; x86 cannot validate this path')
    if os.environ.get('CARGO_BUILD_TARGET', host) != host:
        raise ValueError('cross execution is not a native regression run')
    if os.environ.get('CARGO_ENCODED_RUSTFLAGS') or 'curve25519_dalek_' in os.environ.get('RUSTFLAGS', ''):
        raise ValueError('use default production backend/bit selection')
    output = root / '.cache/dalek-checks' / uuid.uuid4().hex
    output.mkdir(parents=True)
    cases = [
        ('curve', ['--manifest-path', 'core/e2ee-mls/vendor/curve25519_dalek/Cargo.toml',
                   '--features', 'safetap-shared-fixed-b'], 'safetap_shared_b_tests', [
            'safetap_shared_b_tests::all32_entries_four_coordinates_and_odd_shifted_points_match',
            'safetap_shared_b_tests::reference_lookups_match_owned_lookups_with_full_65bit_carries_and_mixed_order',
            'safetap_shared_b_tests::fixed_public_table_is_send_sync_and_shared_immutable']),
        ('ed25519', ['--manifest-path', 'core/e2ee-mls/vendor/ed25519_dalek/Cargo.toml',
                    '--features', 'safetap-shared-fixed-b'], 'safetap_prepared_tests', [
            'verifying::safetap_prepared_tests::prepared_path_is_enabled_and_matches_strict_on_valid_and_invalid_signatures',
            'verifying::safetap_prepared_tests::mixed_order_public_keys_match_strict_for_accepted_and_rejected_equations']),
        ('provider', ['--manifest-path', 'core/e2ee-mls/Cargo.toml', '-p', 'openmls_rust_crypto'],
         'provider::public_verifier_cache::tests::', [
             'provider::public_verifier_cache::tests::cached_and_original_verifiers_agree_on_valid_and_changed_messages_signatures_and_keys',
             'provider::public_verifier_cache::tests::noncanonical_scalar_small_order_and_noncanonical_point_decisions_remain_strict',
             'provider::public_verifier_cache::tests::successful_parse_only_fifo_capacity_and_eviction_are_bounded',
             'provider::public_verifier_cache::tests::parallel_hits_and_insertions_do_not_duplicate_fifo_or_hold_verification_lock',
             'provider::public_verifier_cache::tests::poisoned_cache_falls_back_to_exact_original_parser_and_strict_verification',
             'provider::public_verifier_cache::tests::cached_public_values_are_shared_by_arc_and_unprepared_poison_fallback_is_original_strict',
             'provider::public_verifier_cache::tests::byte_budget_evicts_by_actual_type_cost_and_duplicate_arc_is_not_double_charged',
             'provider::public_verifier_cache::tests::production_capacity_and_byte_limits_hold_and_weak_keys_skip_heavy_preparation',
             'provider::public_verifier_cache::tests::cold_miss_verifies_before_the_cached_hit_and_preserves_arc_identity',
         ]),
    ]
    if host == 'aarch64-apple-darwin':
        native_case = 'operation_signer::key::drop_tests::native_prepared_owner_wipes_seed_before_release'
        cases.append(('native-key-drop', ['--manifest-path', 'core/e2ee-mls/Cargo.toml',
                     '-p', 'openmls_basic_credential', '--features', 'native-aws-ed25519'], native_case, [native_case]))
    for name, arguments, selector, expected in cases:
        command = ['cargo', 'test', '--locked', '--lib', *arguments, selector, '--', '--nocapture']
        if name == 'provider':
            command.extend(['--skip', 'compare_cached_and_uncached_parse_with_same_strict_verifier'])
        run = subprocess.run(command, cwd=root, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (output / (name + '.log')).write_text(run.stdout)
        if run.returncode:
            print(run.stdout)
        run.check_returncode()
        checked_cases(run.stdout, expected)
    print(json.dumps({'host': host, 'compiler': version.splitlines()[0], 'casesPassed': sum(len(case[3]) for case in cases),
                      'logs': str(output), 'hostedCIExecuted': False}))


if __name__ == '__main__':
    main()
