/*
 * chrono-protocol
 * interop.test.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {test} from 'node:test';
import {readFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {initialize, evaluateSeparate, MlsError} from '../src/index.js';
import {runProtocolChecks, runInvalidChecks} from './protocol-checks.mjs';
await initialize({module_or_path: await readFile(new URL('../wasm/chrono_protocol_web_bg.wasm', import.meta.url))});
test('bound MLS round trip rejects tamper, wrong identity, replay and routing substitution', runProtocolChecks);
test('malformed metadata and forbidden inline state fail closed', runInvalidChecks);
test('request bounds match the Rust FFI: up to 128 MiB reaches the evaluator, beyond is refused', async () => {
  // Same module instance that initialize() loaded, for the adapter's own check.
  const wasm = await import('../wasm/chrono_protocol_web.js');
  const limit = 128 * 1024 * 1024;
  // JSON whitespace: inside the bound, so the native evaluator rejects it with a status.
  for (const size of [8 * 1024 * 1024 + 1, limit]) {
    assert.throws(() => evaluateSeparate(new Uint8Array(size).fill(0x20)), error => error instanceof MlsError);
  }
  const over = new Uint8Array(limit + 1).fill(0x20);
  assert.throws(() => evaluateSeparate(over), TypeError);
  assert.throws(() => wasm.evaluateSeparate(over, new Uint8Array()), /invalid input bounds/);
  assert.throws(() => evaluateSeparate(new Uint8Array([0x20]), new Uint8Array(32 * 1024 * 1024 + 1)), TypeError);
});
