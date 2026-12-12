#
# chrono-protocol
# test_apple_package_guards.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Bind post-verification candidate reads to the signed inventory, not a mutable receipt."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from prepare_apple_package import candidate_receipt

class ApplePackageGuardTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name);(self.root/'library.a').write_bytes(b'public dummy native bytes')
        self.receipt={'files':{'library.a':hashlib.sha256((self.root/'library.a').read_bytes()).hexdigest()}}
        self.path=self.root/'receipt.json';self.path.write_text(json.dumps(self.receipt))
        self.signed={**self.receipt['files'],'receipt.json':hashlib.sha256(self.path.read_bytes()).hexdigest()}
    def test_receipt_is_bound_to_verified_signed_bytes(self):
        self.assertEqual(candidate_receipt(self.root,self.signed),self.receipt)
    def test_changed_receipt_and_payload_cannot_replace_signed_inputs(self):
        (self.root/'library.a').write_bytes(b'replacement')
        self.receipt['files']['library.a']=hashlib.sha256((self.root/'library.a').read_bytes()).hexdigest()
        self.path.write_text(json.dumps(self.receipt))
        with self.assertRaisesRegex(ValueError,'signed candidate receipt changed'):
            candidate_receipt(self.root,self.signed)
    def test_unchanged_receipt_still_rejects_changed_native_bytes(self):
        (self.root/'library.a').write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError,'candidate file mismatch'):
            candidate_receipt(self.root,self.signed)
    def test_receipt_must_agree_with_signed_file_membership(self):
        self.signed.pop('library.a')
        with self.assertRaisesRegex(ValueError,'differs from signed inventory'):
            candidate_receipt(self.root,self.signed)

ROOT=Path(__file__).resolve().parents[2]

def mib_constants(text,pattern):
    """Maps each name to bytes for `NAME ... = A * 1024 * 1024` style declarations."""
    import re
    return {name:int(value)*1024*1024 for name,value in re.findall(pattern,text)}

class SwiftBoundsTests(unittest.TestCase):
    """The Swift wrapper must not reject a response the Rust FFI may produce."""
    def test_swift_bounds_equal_rust_ffi_bounds(self):
        rust=mib_constants((ROOT/'core/e2ee-mls/ffi/src/limits.rs').read_text(),
                           r'const (MAX_REQUEST|MAX_STATE|MAX_RESULT): usize = (\d+) \* 1024 \* 1024;')
        swift=mib_constants((ROOT/'packages/apple/Sources/ChronoProtocol/ChronoProtocol.swift').read_text(),
                            r'static let (max\w+) = (\d+) \* 1024 \* 1024')
        self.assertEqual(len(rust),3);self.assertEqual(len(swift),3)
        self.assertEqual(swift,{'maxRequest':rust['MAX_REQUEST'],'maxState':rust['MAX_STATE'],
                                'maxResult':rust['MAX_RESULT']})
    def test_android_jni_request_bounds_equal_rust_ffi_bounds(self):
        import re
        rust=mib_constants((ROOT/'core/e2ee-mls/ffi/src/limits.rs').read_text(),
                           r'const (MAX_REQUEST|MAX_STATE): usize = (\d+) \* 1024 \* 1024;')
        source=(ROOT/'packages/android/native_bridge.c').read_text()
        body=source.split('NativeBridge_evaluateSeparate',1)[1].split('st_mls_evaluate_separate',1)[0]
        meta=re.search(r'read_bytes\(env, metadata, (\d+) \* 1024 \* 1024',body)
        state=re.search(r'read_bytes\(env, state, (\d+) \* 1024 \* 1024',body)
        self.assertEqual(int(meta.group(1))*1024*1024,rust['MAX_REQUEST'])
        self.assertEqual(int(state.group(1))*1024*1024,rust['MAX_STATE'])
    def test_web_request_bounds_equal_rust_ffi_bounds(self):
        rust=mib_constants((ROOT/'core/e2ee-mls/ffi/src/limits.rs').read_text(),
                           r'const (MAX_REQUEST|MAX_STATE): usize = (\d+) \* 1024 \* 1024;')
        adapter=(ROOT/'core/e2ee-mls/web-adapter/src/lib.rs').read_text()
        body=adapter.split('pub fn evaluate_separate',1)[1].split('st_mls_evaluate_separate(',1)[0]
        self.assertNotIn('1024',body)
        self.assertIn('metadata.len() > MAX_REQUEST',body);self.assertIn('state.len() > MAX_STATE',body)
        script=(ROOT/'packages/web/src/index.js').read_text()
        js=mib_constants(script,r'const (MAX_REQUEST|MAX_STATE) = (\d+) \* 1024 \* 1024;')
        self.assertEqual(js,rust)
        body=script.split('export function evaluateSeparate',1)[1].split('engine.evaluateSeparate',1)[0]
        self.assertNotIn('1024',body)
        self.assertIn('metadata.length > MAX_REQUEST',body);self.assertIn('state.length > MAX_STATE',body)
    def test_java_bridge_documents_the_rust_ffi_bounds(self):
        import re
        rust=mib_constants((ROOT/'core/e2ee-mls/ffi/src/limits.rs').read_text(),
                           r'const (MAX_REQUEST|MAX_STATE): usize = (\d+) \* 1024 \* 1024;')
        java=(ROOT/'packages/android/java/jp/co/chrono/protocol/NativeBridge.java').read_text()
        stated=re.search(r'Metadata <=(\d+)MiB, state <=(\d+)MiB',java)
        self.assertEqual((int(stated.group(1))*1024*1024,int(stated.group(2))*1024*1024),
                         (rust['MAX_REQUEST'],rust['MAX_STATE']))
    def test_swift_evaluate_uses_only_the_named_bounds(self):
        source=(ROOT/'packages/apple/Sources/ChronoProtocol/ChronoProtocol.swift').read_text()
        body=source.split('public func evaluate',1)[1].split('public func archiveKey',1)[0]
        self.assertNotIn('1024',body)
        for name in ('Self.maxRequest','Self.maxState','Self.maxResult'):
            self.assertIn(name,body)
