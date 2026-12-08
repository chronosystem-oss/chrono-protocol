/*
 * chrono-protocol
 * media.js
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import sodium from 'libsodium-wrappers-sumo';
const CHUNK = 1024 * 1024, LIMIT = 10 * CHUNK, HEADER = 44;
const MAGIC = new TextEncoder().encode('STMEDIA1');
const equal = (a,b) => a.length === b.length && sodium.memcmp(a,b);
const abort = signal => { if (signal?.aborted) throw new DOMException('Cancelled', 'AbortError'); };
function workerOnly() {
  if (typeof window !== 'undefined') throw new Error('Run media crypto in a dedicated Worker');
}
async function provider() {
  workerOnly(); await sodium.ready;
  if (sodium.sodium_version_string() !== '1.0.22') throw new Error('Unsupported sodium version');
}
function bytes(value, size, name) {
  if (!(value instanceof Uint8Array) || value.length !== size) throw new TypeError('Invalid ' + name);
  return new Uint8Array(value);
}
function bindingBytes(value) {
  const b = bytes(value, 65, 'binding');
  if (b[0] < 1 || b[0] > 3) throw new TypeError('Invalid environment');
  for (let p=1;p<65;p+=16) if (!b.subarray(p,p+16).some(x=>x!==0)) throw new TypeError('Empty binding ID');
  return b;
}
function blob(input, limit) {
  if (input instanceof Blob) { if(input.size>limit)throw new RangeError("Media limit exceeded");return input; }
  if (input instanceof Uint8Array) {if(input.length>limit)throw new RangeError("Media limit exceeded");return new Blob([input]);}
  throw new TypeError('Blob or Uint8Array required');
}
function aad(header, binding, index) {
  const out = new Uint8Array(117);out.set(header);out.set(binding,44);
  new DataView(out.buffer).setBigUint64(109, BigInt(index),false);return out;
}
function wipeState(pointer) {
  if (!pointer) return;
  // Owned opaque state allocated by the pinned wrapper. Clear before _free.
  const impl = sodium.libsodium, length = impl._crypto_secretstream_xchacha20poly1305_statebytes();
  impl.HEAPU8.fill(0,pointer,pointer+length);impl._free(pointer);
}
async function digest(input, signal) {
  let state = sodium.crypto_hash_sha256_init();
  try {
    for (let p=0;p<input.size;p+=CHUNK) {
      abort(signal);
      sodium.crypto_hash_sha256_update(state,new Uint8Array(await input.slice(p,p+CHUNK).arrayBuffer()));
    }
    abort(signal);
    const out = sodium.crypto_hash_sha256_final(state);state=0;return out;
  } finally {
    if (state) { const impl=sodium.libsodium;impl.HEAPU8.fill(0,state,state+impl._crypto_hash_sha256_statebytes());impl._free(state); }
  }
}
/** Opaque binary attachments, independent of filename/MIME. Obtain binding,
 * plaintext length and expected digest from an authenticated MLS manifest. */
export async function sealMedia(input, key, binding, {signal} = {}) {
  workerOnly();
  const data = blob(input,LIMIT), bind = bindingBytes(binding);
  if (data.size > LIMIT) throw new RangeError('Media limit exceeded');
  const secret = bytes(key,32,'key');
  let state=0;
  try {
    await provider();abort(signal);
    const initial = sodium.crypto_secretstream_xchacha20poly1305_init_push(secret);state=initial.state;
    const header=new Uint8Array(HEADER);header.set(MAGIC);const view=new DataView(header.buffer);
    view.setUint32(8,CHUNK,false);view.setBigUint64(12,BigInt(data.size),false);header.set(initial.header,20);
    const parts=[header];let offset=0,index=0;
    do {
      abort(signal);const count=Math.min(CHUNK,data.size-offset);
      const plain=new Uint8Array(await data.slice(offset,offset+count).arrayBuffer());
      try {
        abort(signal);offset+=count;
        const encrypted=sodium.crypto_secretstream_xchacha20poly1305_push(state,plain,aad(header,bind,index++),
          offset===data.size?sodium.crypto_secretstream_xchacha20poly1305_TAG_FINAL:sodium.crypto_secretstream_xchacha20poly1305_TAG_MESSAGE);
        const size=new Uint8Array(4);new DataView(size.buffer).setUint32(0,encrypted.length,false);parts.push(size,encrypted);
      } finally { sodium.memzero(plain); }
    } while(offset<data.size);
    const ciphertext=new Blob(parts);return {ciphertext,digest:await digest(ciphertext,signal)};
  } finally { secret.fill(0);bind.fill(0);wipeState(state); }
}
/** No plaintext is returned until digest, every chunk, FINAL, length and EOF
 * all verify. Immutable returned Blob copies are not guaranteed erasable. */
export async function openMedia(input, key, binding, expectedLength, expectedDigest, {signal} = {}) {
  workerOnly();
  if (!Number.isSafeInteger(expectedLength) || expectedLength<0 || expectedLength>LIMIT) throw new RangeError('Invalid media length');
  const expectedSize=HEADER+expectedLength+21*Math.max(1,Math.ceil(expectedLength/CHUNK));
  const bind=bindingBytes(binding),wanted=bytes(expectedDigest,32,'digest'),data=blob(input,expectedSize);
  const secret=bytes(key,32,'key');
  let state=0;const parts=[];
  try {
    await provider();abort(signal);
    if (data.size!==expectedSize || !equal(await digest(data,signal),wanted)) throw new Error('Media rejected');
    const header=new Uint8Array(await data.slice(0,HEADER).arrayBuffer()),view=new DataView(header.buffer);
    if (!equal(header.subarray(0,8),MAGIC) || view.getUint32(8,false)!==CHUNK || view.getBigUint64(12,false)!==BigInt(expectedLength)) throw new Error('Media rejected');
    state=sodium.crypto_secretstream_xchacha20poly1305_init_pull(header.subarray(20),secret);
    let offset=HEADER,remaining=expectedLength,index=0;
    do {
      abort(signal);const lengthBytes=new Uint8Array(await data.slice(offset,offset+4).arrayBuffer());offset+=4;
      if (lengthBytes.length!==4) throw new Error('Media rejected');
      const size=new DataView(lengthBytes.buffer).getUint32(0,false),count=Math.min(CHUNK,remaining);
      if(size!==count+17) throw new Error('Media rejected');
      const encrypted=new Uint8Array(await data.slice(offset,offset+size).arrayBuffer());offset+=size;
      const record=sodium.crypto_secretstream_xchacha20poly1305_pull(state,encrypted,aad(header,bind,index++));
      remaining-=count;
      if (!record) throw new Error('Media rejected');
      if (record.message.length!==count || record.tag!==(remaining===0?sodium.crypto_secretstream_xchacha20poly1305_TAG_FINAL:sodium.crypto_secretstream_xchacha20poly1305_TAG_MESSAGE)) {
        sodium.memzero(record.message);throw new Error('Media rejected');
      }
      parts.push(record.message);
    } while(remaining>0);
    abort(signal);if(offset!==data.size) throw new Error('Media rejected');
    return new Blob(parts);
  } finally { for (const p of parts) sodium.memzero(p);secret.fill(0);bind.fill(0);wanted.fill(0);wipeState(state); }
}
export async function randomMediaKey() { await provider();return sodium.crypto_secretstream_xchacha20poly1305_keygen(); }
