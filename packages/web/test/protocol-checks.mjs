/*
 * chrono-protocol
 * protocol-checks.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {evaluateSeparate,MlsError} from '../src/index.js';
const encoder = new TextEncoder();
const decoder = new TextDecoder();
const assert = {
  deepEqual(a, b) { if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error('dummy values differ'); },
  notDeepEqual(a, b) { if (JSON.stringify(a) === JSON.stringify(b)) throw new Error('unexpected matching values'); },
  throws(fn, expected=3) {
    try {fn();} catch(error) {
      if(expected===TypeError ? error instanceof TypeError : error instanceof MlsError && error.status===expected) return;
      throw new Error('unexpected rejection class or native status');
    }
    throw new Error('rejection required');
  }
};
const identity = n => [...encoder.encode('STIDENT1'), 1, ...Array(16).fill(n), ...Array(16).fill(n+10), 0,0,0,0,0,0,0,1];
const call = (request, state) => {
  const result = evaluateSeparate(encoder.encode(JSON.stringify(request)), state);
  return {...JSON.parse(decoder.decode(result.metadata)), state: result.state};
};
const route = (sender, recipient, logical) => ({version:1, environment:1,
  thread_id:Array(16).fill(3),group_id:Array(16).fill(4),group_generation:1,mls_epoch:1,
  sender_credential:identity(sender),recipient_credential:identity(recipient),
  logical_id:Array(16).fill(logical),attempt_id:Array(16).fill(logical+1)});

export function runProtocolChecks() {
  const a = call({operation:'bootstrap_bound',identity:identity(1)});
  const b = call({operation:'bootstrap_bound',identity:identity(2)});
  const ap = call({operation:'public_identity'}, a.state);
  const bp = call({operation:'public_identity'}, b.state);
  const third=call({operation:'bootstrap_bound',identity:identity(3)});
  const thirdPublic=call({operation:'public_identity'},third.state);
  const kp = call({operation:'key_package'}, b.state);
  assert.notDeepEqual(ap.public_key, bp.public_key);
  assert.throws(() => call({operation:'open_pinned',group_id:Array(16).fill(4),
    peer_identity:identity(2),key_package:kp.wire,public_key:ap.public_key}, a.state),1);
  assert.throws(() => call({operation:'open_pinned',group_id:Array(16).fill(4),
    peer_identity:identity(2),key_package:kp.wire,public_key:thirdPublic.public_key}, a.state),4);
  const opened = call({operation:'open_pinned',group_id:Array(16).fill(4),
    peer_identity:identity(2),key_package:kp.wire,public_key:bp.public_key}, a.state);
  const merged = call({operation:'merge'}, opened.state);
  const joined = call({operation:'join_pinned',group_id:Array(16).fill(4),
    peer_identity:identity(1),welcome:opened.welcome,public_key:ap.public_key}, kp.state);
  const body = [...encoder.encode('public dummy WASM message')];
  const sent = call({operation:'send_bound',binding:route(1,2,5),body}, merged.state);
  const corrupted = [...sent.wire]; corrupted[corrupted.length-1] ^= 1;
  assert.throws(() => call({operation:'receive_bound',binding:route(1,2,5),wire:corrupted}, joined.state));
  assert.throws(() => call({operation:'receive_bound',binding:{...route(1,2,5),thread_id:Array(16).fill(99)},wire:sent.wire}, joined.state));
  const received = call({operation:'receive_bound',binding:route(1,2,5),wire:sent.wire}, joined.state);
  assert.deepEqual(received.plaintext, body);
  assert.throws(() => call({operation:'receive_bound',binding:route(1,2,5),wire:sent.wire}, received.state));
  const reply = call({operation:'send_bound',binding:route(2,1,7),body:[79,75]}, received.state);
  assert.deepEqual(call({operation:'receive_bound',binding:route(2,1,7),wire:reply.wire},sent.state).plaintext,[79,75]);

}

export function runInvalidChecks() {
  assert.throws(() => evaluateSeparate(new Uint8Array()),TypeError);
  assert.throws(() => evaluateSeparate(encoder.encode('{}')),1);
  assert.throws(() => evaluateSeparate(encoder.encode('{"operation":"bootstrap_bound","state":null}')),1);
}
