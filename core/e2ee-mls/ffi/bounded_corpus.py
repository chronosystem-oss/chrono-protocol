#!/usr/bin/env python3
#
# chrono-protocol
# bounded_corpus.py
#
# Created by Kimiharu Miyakoshi on 2026/10/24.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Bounded deterministic malformed-input exercise, not coverage-guided fuzzing.

Only a local dummy pair is used. Secret state stays in process memory; output is
case counts, public status codes and the tested library hash. No server access.
"""
import argparse
import ctypes
import hashlib
import json
from pathlib import Path
import random


class Buffer(ctypes.Structure):
    _fields_ = [('ptr', ctypes.c_void_p), ('len', ctypes.c_size_t)]


class Evaluation(ctypes.Structure):
    _fields_ = [('response', Buffer), ('state', Buffer)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--library', required=True, type=Path)
    parser.add_argument('--result', required=True, type=Path)
    parser.add_argument('--separate', action='store_true', help='Use binary state sidecar ABI')
    args = parser.parse_args()
    if args.result.exists():
        raise SystemExit('Refusing to overwrite prior evidence')
    library = args.library.resolve(strict=True)
    lib = ctypes.CDLL(str(library))
    lib.st_mls_evaluate.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
    lib.st_mls_evaluate.restype = Buffer
    lib.st_mls_free.argtypes = [Buffer]
    lib.st_mls_free.restype = None

    if args.separate:
        lib.st_mls_evaluate_separate.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_void_p, ctypes.c_size_t]
        lib.st_mls_evaluate_separate.restype = Evaluation
        lib.st_mls_free_separate.argtypes = [Evaluation]
        lib.st_mls_free_separate.restype = None

    def raw(payload, state=None):
        request = ctypes.create_string_buffer(payload)
        if args.separate:
            raw_state = bytes(state or [])
            state_buffer = ctypes.create_string_buffer(raw_state)
            out = lib.st_mls_evaluate_separate(request, len(payload), state_buffer, len(raw_state))
            try:
                value = json.loads(ctypes.string_at(out.response.ptr, out.response.len))
                if 'state' in value:
                    raise RuntimeError('Binary ABI returned state inside JSON')
                if out.state.len:
                    value['state'] = list(ctypes.string_at(out.state.ptr, out.state.len))
                return value
            finally:
                lib.st_mls_free_separate(out)
                ctypes.memset(request, 0, len(request))
                ctypes.memset(state_buffer, 0, len(state_buffer))
        out = lib.st_mls_evaluate(request, len(payload))
        try:
            return json.loads(ctypes.string_at(out.ptr, out.len))
        finally:
            lib.st_mls_free(out)
            ctypes.memset(request, 0, len(request))

    def call(op, **fields):
        state = fields.pop('state', None) if args.separate else None
        return raw(json.dumps(dict(operation=op, **fields)).encode(), state)

    def ok(op, **fields):
        result = call(op, **fields)
        if result['status'] != 0:
            raise RuntimeError('Valid fixture operation rejected')
        return result

    def text(value):
        return list(value.encode())

    alice = ok('bootstrap', identity=text('bounded-alice'))['state']
    bob = ok('bootstrap', identity=text('bounded-bob'))['state']
    package = ok('key_package', state=bob)
    opened = ok('open', state=alice, group_id=text('bounded-group'),
                peer_identity=text('bounded-bob'), key_package=package['wire'])
    bob = ok('join', state=package['state'], group_id=text('bounded-group'),
             peer_identity=text('bounded-alice'), welcome=opened['welcome'])['state']
    alice = ok('merge', state=opened['state'])['state']
    body = text('safetap-bounded-corpus-dummy-message')
    sent = ok('send', state=alice, body=body)
    rng = random.Random(20261024)
    statuses = {}
    counts = {'raw_json_rejections': 0, 'wire_rejections': 0, 'state_rejections': 0}

    def rejected(response, category):
        status = response.get('status')
        if status not in (1, 2, 3, 4, 5) or set(response) != {'status'}:
            raise RuntimeError('Unexpected success, panic status or secret fields on rejection')
        statuses[str(status)] = statuses.get(str(status), 0) + 1
        counts[category] += 1

    for index in range(1000):
        # Invalid UTF-8 leading byte, truncation of an object, or unknown fields.
        payload = (b'\xff' + rng.randbytes(index % 512) if index % 2 else
                   json.dumps({'operation': 'bootstrap', 'unexpected': index}).encode())
        rejected(raw(payload), 'raw_json_rejections')
    wire = sent['wire']
    for index in range(1000):
        malformed = wire[:rng.randrange(len(wire))] if index % 2 else list(wire)
        if index % 2 == 0:
            at = rng.randrange(len(malformed))
            malformed[at] ^= rng.randrange(1, 256)
        rejected(call('receive', state=bob, wire=malformed), 'wire_rejections')
    for index in range(1000):
        rejected(call('inspect', state=list(b'{invalid-state') +
                      list(rng.randbytes(index % 128))), 'state_rejections')

    # All failures used the same durable base, which must still decrypt once.
    received = ok('receive', state=bob, wire=wire)
    if received.get('plaintext') != body:
        raise RuntimeError('Valid retry failed after malformed corpus')
    rejected(call('receive', state=received['state'], wire=wire), 'wire_rejections')
    args.result.parent.mkdir(parents=True, exist_ok=True)
    args.result.write_text(json.dumps({
        'status': 'passed', 'seed': 20261024, 'counts': counts,
        'abi': 'separate' if args.separate else 'json',
        'rejected_total': sum(counts.values()), 'status_counts': statuses,
        'valid_retry_decrypted': True, 'panic_status_count': 0,
        'library': str(library),
        'library_sha256': hashlib.sha256(library.read_bytes()).hexdigest(),
        'script_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'limitations': ['Not coverage-guided fuzzing or sanitizer execution',
                        'No timing, OOM, invalid foreign pointer or real OS lifecycle proof',
                        'Python and SDK heap copies are not fully zeroized'],
    }, indent=2) + '\n')
    print('Bounded malformed-input corpus passed; rejected=' + str(sum(counts.values())))


if __name__ == '__main__':
    main()
