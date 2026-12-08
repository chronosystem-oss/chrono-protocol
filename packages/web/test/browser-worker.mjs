/*
 * chrono-protocol
 * browser-worker.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {initialize} from '../src/index.js';
import {runProtocolChecks, runInvalidChecks} from './protocol-checks.mjs';
import {runVaultReliabilityChecks} from './vault-reliability.mjs';
import {runVaultChecks} from './vault-browser.mjs';
import {sealMedia,openMedia,randomMediaKey} from '../src/media.js';
let phase="initialize";
try {
  await initialize();
  const warmKey=await randomMediaKey();warmKey.fill(0);
  postMessage({ready:true});
  await new Promise(resolve=>{onmessage=event=>{if(event.data==='run')resolve();};});
  phase="protocol";runProtocolChecks();
  runInvalidChecks();
  phase="media";const key=new Uint8Array(32).fill(7),binding=new Uint8Array(65).fill(1),body=new Uint8Array(1048593).fill(4);
  const sealed=await sealMedia(body,key,binding);
  const opened=await openMedia(sealed.ciphertext,key,binding,body.length,sealed.digest);
  if(opened.size!==body.length)throw new Error('Media mismatch');
  phase="vault";const vault=await runVaultChecks();
  phase="reliability";const reliability=await runVaultReliabilityChecks();
  postMessage({passed: true, reliability, suites: 2,mediaPassed:true,vault});
} catch(error) {
  postMessage({passed: false,phase,kind:error.name,detail:/^[A-Za-z0-9 -]{1,80}$/.test(error.message)?error.message:"redacted"});
}
