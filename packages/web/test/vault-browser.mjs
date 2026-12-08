/*
 * chrono-protocol
 * vault-browser.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {BrowserVault,VaultError} from '../src/vault.js';
const e=new TextEncoder(),d=new TextDecoder();
const assert=(condition)=>{if(!condition)throw new Error('Vault assertion failed');};
const rejected=async (fn,code)=>{try{await fn();}catch(error){assert((error instanceof VaultError && error.code===code)||(error instanceof DOMException && error.name===code));return;}throw new Error('Expected rejection');};
const req=r=>new Promise((resolve,reject)=>{r.onsuccess=()=>resolve(r.result);r.onerror=reject;});
async function inspect(name, mutate) {
  const db=await req(indexedDB.open(name));
  try{return await mutate(db);}finally{db.close();}
}
export async function runVaultChecks() {
  const databaseName='chrono-test-'+crypto.randomUUID(),owner='dummy-owner',generation=1;
  let vault,other,rival,next,external;
  try {
    vault=await BrowserVault.open({databaseName,owner,generation});
    assert(await vault.revision()===0);
    assert(await vault.commit({expectedRevision:0,state:e.encode('PRIVATE-STATE-CANARY'),outbox:[{id:'send1',bytes:e.encode('PRIVATE-OUTBOX-CANARY')}],history:[{id:'msg1',bytes:e.encode('PRIVATE-HISTORY-CANARY')} ]})===1);
    assert(d.decode(await vault.read('state'))==='PRIVATE-STATE-CANARY');
    assert(d.decode(await vault.read('outbox','send1'))==='PRIVATE-OUTBOX-CANARY');
    // Read failures reject the API but must not leak an unobserved transaction
    // rejection to the Worker global scope or alter committed state/outbox/history.
    for(const [storeName,operation] of [
      ['heads',()=>vault.revision()],['records',()=>vault.read('history','msg1')]
    ]) {
      const unhandled=[],originalGet=IDBObjectStore.prototype.get;
      let injected=false;
      const onUnhandled=event=>{unhandled.push(event.reason);event.preventDefault();};
      addEventListener('unhandledrejection',onUnhandled);
      try {
        IDBObjectStore.prototype.get=function(key) {
          const result=originalGet.call(this,key);
          if(!injected && this.name===storeName && this.transaction.mode==='readonly') {
            injected=true;const transaction=this.transaction;queueMicrotask(()=>transaction.abort());
          }
          return result;
        };
        await rejected(operation,'aborted');
        // IDB request-error and transaction-abort events have distinct delivery.
        await new Promise(resolve=>setTimeout(resolve,50));
        assert(injected && unhandled.length===0);
      } finally {
        IDBObjectStore.prototype.get=originalGet;
        removeEventListener('unhandledrejection',onUnhandled);
      }
      assert(await vault.revision()===1);
      assert(d.decode(await vault.read('state'))==='PRIVATE-STATE-CANARY');
      assert(d.decode(await vault.read('outbox','send1'))==='PRIVATE-OUTBOX-CANARY');
      assert(d.decode(await vault.read('history','msg1'))==='PRIVATE-HISTORY-CANARY');
    }
    assert(JSON.stringify(await vault.listIDs('outbox'))===JSON.stringify(['send1']));
    await inspect(databaseName,async db=>{
      const tx=db.transaction(['keys','records']);
      const key=await req(tx.objectStore('keys').get([owner,1]));assert(key.extractable===false);await rejected(()=>crypto.subtle.exportKey('raw',key),'InvalidAccessError');
      const rows=await req(db.transaction('records').objectStore('records').getAll());assert(rows.length===3);
      for(const row of rows)assert(!d.decode(new Uint8Array(row.ciphertext)).includes('PRIVATE-'));
    });
    vault.close();vault=await BrowserVault.open({databaseName,owner,generation});
    assert(d.decode(await vault.read('state'))==='PRIVATE-STATE-CANARY');
    other=await BrowserVault.open({databaseName,owner:'other-owner',generation:1});assert(await other.read('state')===null);
    await rejected(()=>vault.commit({expectedRevision:0,state:e.encode('stale')}),'revision_conflict');
    rival=await BrowserVault.open({databaseName,owner,generation});
    const commits=await Promise.allSettled([vault.commit({expectedRevision:1,state:e.encode('winner1')}),rival.commit({expectedRevision:1,state:e.encode('winner2')})]);
    assert(commits.filter(r=>r.status==='fulfilled').length===1);assert(commits.find(r=>r.status==='rejected').reason.code==='revision_conflict');assert(await vault.revision()===2);
    const abort=AbortSignal.abort();await rejected(()=>vault.commit({expectedRevision:2,state:e.encode('cancelled'),signal:abort}),'cancelled');assert(await vault.revision()===2);
    const originalPut=IDBObjectStore.prototype.put;
    try {
      IDBObjectStore.prototype.put=function(value,key) {
        const result=originalPut.call(this,value,key);
        if(this.name==='records' && Array.isArray(key) && key[3]==='abort-history') {
          const transaction=this.transaction;result.addEventListener('success',()=>transaction.abort());
        }
        return result;
      };
      await rejected(()=>vault.commit({expectedRevision:2,state:e.encode('must-rollback'),
        outbox:[{id:'abort-outbox',bytes:e.encode('not-committed')}],history:[{id:'abort-history',bytes:e.encode('not-committed')}]}),'aborted');
    } finally {IDBObjectStore.prototype.put=originalPut;}
    assert(await vault.revision()===2);assert(await vault.read('outbox','abort-outbox')===null);assert(await vault.read('history','abort-history')===null);
    // Swap encrypted records while retaining the destination's identity: AAD must reject it.
    await inspect(databaseName,async db=>{
      const tx=db.transaction('records','readwrite'),rows=tx.objectStore('records');
      const get=rows.get([owner,1,'history','msg1']);
      await new Promise((resolve,reject)=>{get.onsuccess=()=>rows.put({...get.result,kind:'outbox',id:'substituted'},[owner,1,'outbox','substituted']);tx.oncomplete=resolve;tx.onabort=reject;});
    });
    await rejected(()=>vault.read('outbox','substituted'),'OperationError');
    const currentState=await vault.read('state');
    const deletes=['send1'];
    const acknowledgement=vault.commit({expectedRevision:2,state:currentState,deleteOutbox:deletes});deletes[0]='substituted';await acknowledgement;
    assert(await vault.read('outbox','send1')===null);
    const delayed=rival.commit({expectedRevision:3,state:new Uint8Array(2*1024*1024).fill(8)}).then(()=>true,()=>false);
    await vault.revoke();await delayed;await rejected(()=>rival.commit({expectedRevision:3,state:e.encode("stale")}), 'stale_generation');await rejected(()=>rival.read('state'),'stale_generation');await rejected(()=>BrowserVault.open({databaseName,owner,generation:1}),'stale_generation');
    next=await BrowserVault.open({databaseName,owner,generation:2});assert(await next.read('state')===null);
    assert(await next.commit({expectedRevision:0,state:e.encode('new-generation')})===1);
    assert(await other.revision()===0);
    for(const options of [{length:256,extractable:true},{length:128,extractable:false}]) {
      const invalidKey=await crypto.subtle.generateKey({name:'AES-GCM',length:options.length},options.extractable,['encrypt','decrypt']);
      await rejected(()=>BrowserVault.open({databaseName,owner:'invalid-key',generation:1,externalKey:invalidKey}),'invalid_input');
    }
    const externalKey=await crypto.subtle.generateKey({name:'AES-GCM',length:256},false,['encrypt','decrypt']);
    external=await BrowserVault.open({databaseName,owner:'external-owner',generation:1,externalKey});
    await external.commit({expectedRevision:0,state:e.encode('external-protected')});external.close();
    await rejected(()=>BrowserVault.open({databaseName,owner:'external-owner',generation:1}),'stale_generation');
    const wrongKey=await crypto.subtle.generateKey({name:'AES-GCM',length:256},false,['encrypt','decrypt']);
    await rejected(()=>BrowserVault.open({databaseName,owner:'external-owner',generation:1,externalKey:wrongKey}),'OperationError');
    external=await BrowserVault.open({databaseName,owner:'external-owner',generation:1,externalKey});
    assert(d.decode(await external.read('state'))==='external-protected');
    await inspect(databaseName,async db=>{const tx=db.transaction('keys');assert(await req(tx.objectStore('keys').get(['external-owner',1]))===undefined);});
    return {vaultPassed:true,readonlyHeadAbortHandled:true,readonlyRecordAbortHandled:true,nonExtractableKey:true,reopen:true,ownerIsolation:true,casSingleWinner:true,revocation:true,tamperRejected:true,cancelledCommitUnchanged:true,storageAbortRolledBack:true,externalKeyNotPersisted:true,ackedOutboxRemoved:true,wrongExternalKeyRejected:true,invalidKeyParametersRejected:true,deleteListSnapshotted:true};
  } finally {
    for(const v of [vault,other,rival,next,external])v?.close();
    await req(indexedDB.deleteDatabase(databaseName));
  }
}
