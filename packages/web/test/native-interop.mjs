/*
 * chrono-protocol
 * native-interop.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {mkdtemp, readFile, writeFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join, isAbsolute} from 'node:path';
import {execFileSync} from 'node:child_process';
import assert from 'node:assert/strict';
import {initialize, evaluateSeparate} from '../src/index.js';
const executable = process.env.CHRONO_NATIVE_INTEROP;
if (!executable || !isAbsolute(executable)) throw new Error('absolute CHRONO_NATIVE_INTEROP required');
await initialize({module_or_path: await readFile(new URL('../wasm/chrono_protocol_web_bg.wasm', import.meta.url))});
const e = new TextEncoder(), d = new TextDecoder();
const call = (request, state) => {
  const r = evaluateSeparate(e.encode(JSON.stringify(request)), state);
  return {...JSON.parse(d.decode(r.metadata)), state:r.state};
};
const identity = n => [...e.encode('STIDENT1'), 1, ...Array(16).fill(n), ...Array(16).fill(n+10), 0,0,0,0,0,0,0,1];
const route = (a,b,n) => ({version:1,environment:1,thread_id:Array(16).fill(3),group_id:Array(16).fill(4),
  group_generation:1,mls_epoch:1,sender_credential:identity(a),recipient_credential:identity(b),
  logical_id:Array(16).fill(n),attempt_id:Array(16).fill(n+1)});
const directory = await mkdtemp(join(tmpdir(),'chrono-public-dummy-'));
const native = phase => execFileSync(executable,[phase,directory],{stdio:'pipe',timeout:30000});
try {
  native('offer');
  const offer = JSON.parse(await readFile(join(directory,'offer.json'),'utf8'));
  const a = call({operation:'bootstrap_bound',identity:identity(1)});
  const ap = call({operation:'public_identity'},a.state);
  const open = call({operation:'open_pinned',group_id:Array(16).fill(4),peer_identity:identity(2),key_package:offer.wire,public_key:offer.public_key},a.state);
  const merged = call({operation:'merge'},open.state);
  const sent = call({operation:'send_bound',binding:route(1,2,5),body:[...e.encode('public dummy cross-platform request')]},merged.state);
  await writeFile(join(directory,'dispatch.json'),JSON.stringify({welcome:open.welcome,public_key:ap.public_key,wire:sent.wire}),{mode:0o600});
  native('reply');
  const reply = JSON.parse(await readFile(join(directory,'reply.json'),'utf8'));
  assert.equal(d.decode(new Uint8Array(call({operation:'receive_bound',binding:route(2,1,7),wire:reply.wire},sent.state).plaintext)),'public dummy cross-platform response');
  console.log(JSON.stringify({nativeRecipientToWasmSender:true,wasmMessageToNative:true,nativeReplyToWasm:true,passed:true}));
} finally { await rm(directory,{recursive:true,force:true}); }
