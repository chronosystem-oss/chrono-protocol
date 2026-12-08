/*
 * chrono-protocol
 * media.test.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {test} from 'node:test';
import assert from 'node:assert/strict';
import {sealMedia,openMedia} from '../src/media.js';
const key=new Uint8Array(32).fill(7),binding=new Uint8Array(65).fill(1);
test('binary attachments round trip at empty, chunk edge and multi-chunk sizes',async()=>{
  for(const size of [0,1,1024*1024,1024*1024+17]) {
    const body=Uint8Array.from({length:size},(_,i)=>i%251),sealed=await sealMedia(body,key,binding);
    const plain=await openMedia(sealed.ciphertext,key,binding,size,sealed.digest);
    assert.deepEqual(new Uint8Array(await plain.arrayBuffer()),body);
  }
});
test('attachment tamper, wrong binding/key/digest, truncation, extra bytes and length fail closed',async()=>{
  const body=new Uint8Array(777).fill(9),sealed=await sealMedia(body,key,binding);
  const wire=new Uint8Array(await sealed.ciphertext.arrayBuffer());wire[wire.length-1]^=1;
  const wrongBinding=binding.slice();wrongBinding[1]^=1;
  const wrongKey=key.slice();wrongKey[0]^=1;
  const wrongDigest=sealed.digest.slice();wrongDigest[0]^=1;
  for(const args of [
    [wire,key,binding,body.length,sealed.digest],
    [sealed.ciphertext,key,wrongBinding,body.length,sealed.digest],
    [sealed.ciphertext,wrongKey,binding,body.length,sealed.digest],
    [sealed.ciphertext,key,binding,body.length,wrongDigest],
    [sealed.ciphertext.slice(0,-1),key,binding,body.length,sealed.digest],
    [new Blob([sealed.ciphertext,new Uint8Array(1)]),key,binding,body.length,sealed.digest],
    [sealed.ciphertext,key,binding,body.length-1,sealed.digest]]) await assert.rejects(()=>openMedia(...args));
});
test('attachment limits, cancellation and invalid binding are rejected',async()=>{
  const signal=AbortSignal.abort();
  await assert.rejects(()=>sealMedia(new Uint8Array(1),key,binding,{signal}),{name:'AbortError'});
  await assert.rejects(()=>sealMedia(new Blob([new Uint8Array(10*1024*1024+1)]),key,binding));
  await assert.rejects(()=>sealMedia(new Uint8Array(1),key,new Uint8Array(65)));
});

test('caller-owned Buffer inputs remain unchanged after success and cancellation',async()=>{
  const secret=Buffer.alloc(32,7),bound=Buffer.alloc(65,1),body=Buffer.alloc(91,4);
  const encrypted=await sealMedia(body,secret,bound);
  await openMedia(encrypted.ciphertext,secret,bound,body.length,encrypted.digest);
  await assert.rejects(()=>sealMedia(body,secret,bound,{signal:AbortSignal.abort()}));
  assert.deepEqual(secret,Buffer.alloc(32,7));assert.deepEqual(bound,Buffer.alloc(65,1));assert.deepEqual(body,Buffer.alloc(91,4));
});
