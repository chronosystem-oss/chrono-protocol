/*
 * chrono-protocol
 * consumer.ts
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {BrowserVault,VaultError,sealMedia,openMedia,evaluateSeparate} from '../../src/index.js';
async function example(key: CryptoKey) {
  const vault=await BrowserVault.open({owner:'public-dummy',generation:1,externalKey:key});
  const prepared=evaluateSeparate(new Uint8Array([1]));
  await vault.commit({expectedRevision:await vault.revision(),state:prepared.state,
    outbox:[{id:'dummy-send',bytes:prepared.metadata}],history:[]});
  try {await vault.acknowledgeOutbox({expectedRevision:await vault.revision(),ids:['dummy-send']});}
  catch(error) {if(error instanceof VaultError && error.code==='revision_conflict') await vault.revision();else throw error;}
  const ids:string[]=await vault.listIDs('outbox');
  const state:Uint8Array|null=await vault.read('state');
  const secret=new Uint8Array(32),binding=new Uint8Array(65);
  const sealed=await sealMedia(new Blob(),secret,binding);
  const plain:Blob=await openMedia(sealed.ciphertext,secret,binding,0,sealed.digest);
  // @ts-expect-error Unsupported record category must not compile.
  await vault.read('not-a-record-kind');
  vault.close();return {ids,state,plain};
}
void example;
