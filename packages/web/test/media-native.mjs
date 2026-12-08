/*
 * chrono-protocol
 * media-native.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {mkdtemp,readFile,writeFile,rm,realpath} from 'node:fs/promises';
import {join,isAbsolute} from 'node:path';import {tmpdir} from 'node:os';
import {execFileSync} from 'node:child_process';import assert from 'node:assert/strict';
import {sealMedia,openMedia} from '../src/media.js';
const executable=process.env.CHRONO_NATIVE_MEDIA;
if(!executable||!isAbsolute(executable))throw new Error('absolute CHRONO_NATIVE_MEDIA required');
const root=await realpath(await mkdtemp(join(tmpdir(),'chrono-media-dummy-')));
const key=new Uint8Array(32).fill(7),binding=new Uint8Array(65).fill(1);
const body=Uint8Array.from({length:1024*1024+17},(_,i)=>i%251);
try {
  execFileSync(executable,['seal',root],{stdio:'pipe',timeout:30000});
  const opened=await openMedia(new Uint8Array(await readFile(join(root,'media.cipher'))),key,binding,body.length,new Uint8Array(await readFile(join(root,'media.digest'))));
  assert.deepEqual(new Uint8Array(await opened.arrayBuffer()),body);
  // Replace only the attachment. The native archive is an unchanged control;
  // Web archive encryption is intentionally not claimed by this test.
  const sealed=await sealMedia(body,key,binding);
  await writeFile(join(root,'media.cipher'),new Uint8Array(await sealed.ciphertext.arrayBuffer()),{mode:0o600});
  await writeFile(join(root,'media.digest'),sealed.digest,{mode:0o600});
  execFileSync(executable,['open',root],{stdio:'pipe',timeout:30000});
  assert.deepEqual(new Uint8Array(await readFile(join(root,'media.opened'))),body);
  console.log(JSON.stringify({nativeToWebMedia:true,webToNativeMedia:true,wireFormat:'STMEDIA1',passed:true}));
} finally {await rm(root,{recursive:true,force:true});key.fill(0);}
