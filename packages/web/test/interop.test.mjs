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
test('a group of 1,000 opens, joins and updates in WebAssembly, and 1,001 is refused', () => {
  const group_id = Array(16).fill(63), bytes = new TextEncoder(), text = new TextDecoder();
  const call = (request, state) => {
    const result = evaluateSeparate(bytes.encode(JSON.stringify(request)), state);
    return {...JSON.parse(text.decode(result.metadata)), state: result.state};
  };
  const member = number => {
    const id = [number >> 8, number & 255, ...Array(14).fill(90)];
    const identity = [...bytes.encode('STIDENT1'), 1, ...id, ...id, 0, 0, 0, 0, 0, 0, 0, 1];
    const {state} = call({operation: 'bootstrap_bound', identity});
    return {state, pin: {identity, public_key: call({operation: 'public_identity'}, state).public_key}};
  };
  const creator = member(1), people = Array.from({length: 1000}, (_, index) => member(index + 2));
  const invites = people.map(person => {
    const made = call({operation: 'key_package'}, person.state);
    person.state = made.state;
    return {...person.pin, key_package: made.wire};
  });
  assert.throws(() => call({operation: 'roster_open', group_id, roster: invites}, creator.state), MlsError);
  const opened = call({operation: 'roster_open', group_id, roster: invites.slice(0, 999)}, creator.state);
  assert.ok(opened.wire.length > 1024 * 1024 && opened.welcome.length > 1024 * 1024);
  creator.state = call({operation: 'roster_merge', group_id}, opened.state).state;
  const last = people[998], roster = [creator.pin, ...people.slice(0, 998).map(person => person.pin)];
  last.state = call({operation: 'roster_join', group_id, welcome: opened.welcome, roster}, last.state).state;
  const updated = call({operation: 'roster_update', group_id}, creator.state);
  assert.ok(updated.wire.length > 1024 * 1024);
  creator.state = call({operation: 'roster_merge', group_id}, updated.state).state;
  last.state = call({operation: 'roster_receive_control', group_id, wire: updated.wire, roster}, last.state).state;
  const body = [...bytes.encode('hello')], sent = call({operation: 'roster_send', group_id, body}, creator.state);
  assert.deepEqual(call({operation: 'roster_receive', group_id, wire: sent.wire}, last.state).plaintext, body);
});
