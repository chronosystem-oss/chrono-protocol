/*
 * chrono-protocol
 * vault-reliability.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {BrowserVault,VaultError} from '../src/vault.js';
const check=(value,label)=>{if(!value)throw new Error(label);};
const rejected=async (operation,code)=>{
  try {await operation();} catch(error) {
    check(error instanceof VaultError && error.code===code,'Wrong failure code');return error;
  }
  throw new Error('Expected rejection');
};
const request=r=>new Promise((resolve,reject)=>{r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error);});
async function inspect(name,owner) {
  const db=await request(indexedDB.open(name));
  try {
    const tx=db.transaction(['heads','records']);
    const [head,state]=await Promise.all([request(tx.objectStore('heads').get(owner)),
      request(tx.objectStore('records').get([owner,1,'state','current']))]);
    return {head,digest:Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',state.ciphertext))).join(',')};
  } finally {db.close();}
}
async function externalCloseChecks() {
  const name='chrono-external-close-'+crypto.randomUUID();
  let vault,other;
  try {
    vault=await BrowserVault.open({databaseName:name,owner:'owner',generation:1});
    await vault.commit({expectedRevision:0,state:new Uint8Array([7])});
    other=await BrowserVault.open({databaseName:name,owner:'owner',generation:1});
    vault.close();
    check(await other.revision()===1,'Closing one handle invalidated another connection');
    check(await other.commit({expectedRevision:1,state:new Uint8Array([9])})===2,
      'Independent handle could not commit');
    // Actual external deletion dispatches versionchange and waits for the vault
    // connection to close. No private implementation field is accessed.
    await request(indexedDB.deleteDatabase(name));
    for(const handle of [vault,other]) {
      for(const operation of [
        ()=>handle.revision(),()=>handle.read('state'),()=>handle.listIDs('outbox'),
        ()=>handle.commit({expectedRevision:2,state:new Uint8Array([8])}),
        ()=>handle.acknowledgeOutbox({expectedRevision:2,ids:['dummy']}),()=>handle.revoke(),
      ]) await rejected(operation,'closed');
    }
    const names=await indexedDB.databases();
    check(!names.some(db=>db.name===name),'Closed API recreated deleted database');
    return true;
  } finally {vault?.close();other?.close();await request(indexedDB.deleteDatabase(name));}
}
export async function runVaultReliabilityChecks() {
  const databaseName='chrono-reliability-'+crypto.randomUUID(),owner='dummy-owner';
  const txOriginal=IDBDatabase.prototype.transaction,putOriginal=IDBObjectStore.prototype.put,
    deleteOriginal=IDBObjectStore.prototype.delete,encryptOriginal=SubtleCrypto.prototype.encrypt;
  const errors=[],writes=[];let encryptCalls=0,encryptBytes=0,vault,other,rival;
  const unhandled=event=>{errors.push(event.type);event.preventDefault();};
  addEventListener('error',unhandled);addEventListener('unhandledrejection',unhandled);
  IDBDatabase.prototype.transaction=function(stores,mode,options) {
    const tx=txOriginal.call(this,stores,mode,options);
    if(this.name===databaseName && mode==='readwrite') {
      check(options?.durability==='strict' && tx.durability==='strict','Strict durability missing');writes.push(tx);
    }
    return tx;
  };
  SubtleCrypto.prototype.encrypt=function(...args) {encryptCalls++;encryptBytes+=args[2].byteLength;return encryptOriginal.apply(this,args);};
  try {
    vault=await BrowserVault.open({databaseName,owner,generation:1});
    other=await BrowserVault.open({databaseName,owner:'other-owner',generation:1});
    const body=new Uint8Array(2*1024*1024).fill(7),row=id=>({id,bytes:new Uint8Array([4,5,6])});
    await vault.commit({expectedRevision:0,state:body,outbox:['legacy','ack','keep','rollback','late'].map(row),history:[row('history')]});
    await other.commit({expectedRevision:0,state:new Uint8Array([9]),outbox:[row('ack')]});
    const before=await inspect(databaseName,owner),otherBefore=await inspect(databaseName,'other-owner');
    encryptCalls=0;encryptBytes=0;
    const legacyStart=performance.now();
    await vault.commit({expectedRevision:1,state:body,deleteOutbox:['legacy']});
    const legacy={encryptCalls,encryptBytes,milliseconds:performance.now()-legacyStart};
    const stable=await inspect(databaseName,owner);
    encryptCalls=0;encryptBytes=0;
    const ids=['ack'],start=performance.now();
    const ack=vault.acknowledgeOutbox({expectedRevision:2,ids});ids[0]='keep';
    check(await ack===2,'ACK changed revision');
    const fast={encryptCalls,encryptBytes,milliseconds:performance.now()-start};
    const after=await inspect(databaseName,owner),otherAfter=await inspect(databaseName,'other-owner');
    check(fast.encryptCalls===0 && legacy.encryptBytes===body.byteLength,'ACK crypto budget');
    check(after.digest===stable.digest && JSON.stringify(after.head)===JSON.stringify(stable.head),'ACK changed state');
    check(otherAfter.digest===otherBefore.digest,'ACK changed other owner');
    check(await vault.read('outbox','ack')===null && await vault.read('outbox','keep')!==null,'ACK snapshot wrong');
    check(await other.read('outbox','ack')!==null && await vault.read('history','history')!==null,'ACK scope wrong');
    await rejected(()=>vault.acknowledgeOutbox({expectedRevision:1,ids:['keep']}),'revision_conflict');
    await rejected(()=>vault.acknowledgeOutbox({expectedRevision:2,ids:['keep','keep']}),'invalid_input');
    const cancelled=await rejected(()=>vault.commit({expectedRevision:2,state:body,signal:AbortSignal.abort()}),'cancelled');
    check(cancelled.name==='AbortError','Cancellation name lost');
    IDBObjectStore.prototype.put=function(...args) {
      if(this.name==='records') throw new DOMException('Public dummy quota','QuotaExceededError');
      return putOriginal.apply(this,args);
    };
    await rejected(()=>vault.commit({expectedRevision:2,state:new Uint8Array([1])}),'quota_exceeded');
    IDBObjectStore.prototype.put=putOriginal;
    check(await vault.revision()===2 && (await inspect(databaseName,owner)).digest===stable.digest,'Quota changed state');
    // Actual asynchronous request failure (duplicate key) must retain the same
    // atomic rollback and use the storage error category, not cancellation.
    IDBObjectStore.prototype.put=function(...args) {
      return this.name==='records'?this.add(...args):putOriginal.apply(this,args);
    };
    await rejected(()=>vault.commit({expectedRevision:2,state:new Uint8Array([2])}),'storage_error');
    IDBObjectStore.prototype.put=putOriginal;
    check((await inspect(databaseName,owner)).digest===stable.digest,'Request failure changed state');
    let controller=new AbortController();
    IDBObjectStore.prototype.delete=function(...args) {
      const result=deleteOriginal.apply(this,args);
      if(this.name==='records') result.addEventListener('success',()=>controller.abort(),{once:true});
      return result;
    };
    await rejected(()=>vault.acknowledgeOutbox({expectedRevision:2,ids:['rollback'],signal:controller.signal}),'cancelled');
    IDBObjectStore.prototype.delete=deleteOriginal;
    check(await vault.read('outbox','rollback')!==null,'Cancelled ACK deleted data');
    controller=new AbortController();
    IDBObjectStore.prototype.delete=function(...args) {
      const result=deleteOriginal.apply(this,args),tx=this.transaction;
      if(this.name==='records') result.addEventListener('success',()=>{tx.commit();controller.abort();},{once:true});
      return result;
    };
    check(await vault.acknowledgeOutbox({expectedRevision:2,ids:['late'],signal:controller.signal})===2,'Late cancel rejected commit');
    IDBObjectStore.prototype.delete=deleteOriginal;
    check(await vault.read('outbox','late')===null,'Committed ACK missing');
    // Abort during a state write must roll back state and head together.
    controller=new AbortController();
    IDBObjectStore.prototype.put=function(...args) {
      const result=putOriginal.apply(this,args);
      if(this.name==='records') result.addEventListener('success',()=>controller.abort(),{once:true});
      return result;
    };
    await rejected(()=>vault.commit({expectedRevision:2,state:new Uint8Array([6]),signal:controller.signal}),'cancelled');
    IDBObjectStore.prototype.put=putOriginal;
    check(await vault.revision()===2 && (await inspect(databaseName,owner)).digest===stable.digest,'Cancelled state changed data');
    controller=new AbortController();
    IDBObjectStore.prototype.put=function(...args) {
      const result=putOriginal.apply(this,args),tx=this.transaction;
      if(this.name==='heads') result.addEventListener('success',()=>{tx.commit();controller.abort();},{once:true});
      return result;
    };
    check(await vault.commit({expectedRevision:2,state:new Uint8Array([8]),signal:controller.signal})===3,'Late state cancel rejected');
    IDBObjectStore.prototype.put=putOriginal;
    await rejected(()=>vault.acknowledgeOutbox({expectedRevision:2,ids:['keep']}),'revision_conflict');
    IDBDatabase.prototype.transaction=function(stores,mode,options) {
      return txOriginal.call(this,stores,mode,mode==='readwrite'?{durability:'relaxed'}:options);
    };
    await rejected(()=>vault.acknowledgeOutbox({expectedRevision:3,ids:['keep']}),'durability_unavailable');
    IDBDatabase.prototype.transaction=function(stores,mode,options) {
      const tx=txOriginal.call(this,stores,mode,options);
      if(mode==='readwrite') {check(options?.durability==='strict','Strict missing');writes.push(tx);}return tx;
    };
    check(await vault.read('outbox','keep')!==null,'Unsupported durability changed data');
    await vault.acknowledgeOutbox({expectedRevision:3,ids:['keep']});
    const acknowledgements=await Promise.all([vault.acknowledgeOutbox({expectedRevision:3,ids:['absent-a']}),vault.acknowledgeOutbox({expectedRevision:3,ids:['absent-b']})]);
    check(acknowledgements.every(value=>value===3),'Concurrent ACK changed state revision');
    rival=await BrowserVault.open({databaseName,owner,generation:1});
    await vault.revoke();
    await rejected(()=>rival.acknowledgeOutbox({expectedRevision:3,ids:['rollback']}),'stale_generation');
    const externalCloseHandled=await externalCloseChecks();
    // Allow rejection events from the final close checks to reach the global
    // listeners before inspecting/removing them.
    await new Promise(resolve=>setTimeout(resolve,25));
    check(errors.length===0,'Worker global error leaked');
    check(writes.length>=8,'Write coverage missing');check(before.head.revision===1,'Fixture invalid');
    return {passed:true,externalCloseHandled,strictWrites:true,quotaClassified:true,lateCancelHandled:true,ackRollback:true,
      ownerIsolated:true,staleAckRejected:true,unsupportedDurabilityRejected:true,globalErrors:errors.length,
      stateBytes:body.byteLength,legacyAck:legacy,dedicatedAck:fast};
  } finally {
    IDBDatabase.prototype.transaction=txOriginal;IDBObjectStore.prototype.put=putOriginal;
    IDBObjectStore.prototype.delete=deleteOriginal;SubtleCrypto.prototype.encrypt=encryptOriginal;
    for(const item of [vault,other,rival]) item?.close();
    removeEventListener('error',unhandled);removeEventListener('unhandledrejection',unhandled);
    await request(indexedDB.deleteDatabase(databaseName));
  }
}
