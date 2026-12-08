/*
 * chrono-protocol
 * vault.js
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

const encoder=new TextEncoder();
const messages = {
  invalid_input:'Invalid vault input', closed:'Vault closed', stale_generation:'Stale owner generation',
  revision_conflict:'Revision conflict', quota_exceeded:'Storage quota exceeded', storage_error:'Storage failed',
  aborted:'Storage transaction aborted', cancelled:'Cancelled', durability_unavailable:'Strict storage durability unavailable',
  key_rotation_required:'Storage key rotation required', revision_exhausted:'Revision exhausted', record_rejected:'Record rejected',
};
export class VaultError extends Error {
  constructor(code) {super(messages[code]??messages.storage_error);this.code=Object.hasOwn(messages,code)?code:'storage_error';this.name=this.code==='cancelled'?'AbortError':'VaultError';}
}
const failure = error => error instanceof VaultError ? error : new VaultError(
  error?.name==='QuotaExceededError'?'quota_exceeded':error?.name==='AbortError'||!error?'aborted':'storage_error');
const reasons = new WeakMap();
// abort() throws once commit has started. A late cancellation cannot undo a
// committed write: observe its complete/abort result without a global exception.
function stop(tx,error) {
  const previous=reasons.get(tx);reasons.set(tx,error);
  try {tx.abort();return true;}
  catch(e) {if(previous)reasons.set(tx,previous);else reasons.delete(tx);if(e.name!=='InvalidStateError')throw e;return false;}
}
const guarded = (tx,fn) => () => {try{fn();}catch(e){stop(tx,failure(e));}};
const request = r => new Promise((resolve,reject) => {r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(failure(r.error));});
const complete = tx => new Promise((resolve,reject) => {tx.oncomplete=resolve;tx.onabort=()=>reject(reasons.get(tx)??failure(tx.error));tx.onerror=()=>{};});
const connections=new WeakMap();
function assertConnection(db) {if(connections.get(db)?.closed)throw new VaultError('closed');}
function transaction(db,stores,mode='readonly',options) {
  assertConnection(db);
  try {return db.transaction(stores,mode,options);}
  catch(e) {
    if(e.name==='InvalidStateError') {
      const state=connections.get(db);if(state)state.closed=true;
      throw new VaultError('closed');
    }
    throw mode==='readwrite'&&e.name==='TypeError'?new VaultError('durability_unavailable'):failure(e);
  }
}
function writeTransaction(db,stores) {
  const tx=transaction(db,stores,'readwrite',{durability:'strict'});
  if(tx.durability!=='strict') {stop(tx,new VaultError('durability_unavailable'));throw new VaultError('durability_unavailable');}
  return tx;
}
const fail = (code='invalid_input') => {throw new VaultError(code);};
const validOwner = x => typeof x==='string' && /^[A-Za-z0-9_.-]{1,128}$/.test(x);
const validID = validOwner;
const validCount = n => Number.isSafeInteger(n) && n>=0;
const abort = signal => {if(signal?.aborted)throw new VaultError('cancelled');};
const binding = (owner,generation,kind,id,revision) => encoder.encode(JSON.stringify(['chrono-e2ee/vault/v1',owner,generation,kind,id,revision]));

/** Owner-scoped encrypted local storage. Admission/authentication belongs to the
 * host. Same-origin script compromise and full-database rollback are not solved
 * by non-extractable keys or IndexedDB. No localStorage/plaintext key fallback. */
export class BrowserVault {
  #db;#owner;#generation;#key;#keyID;#closed=false;
  constructor(db,owner,generation,key,keyID) {this.#db=db;this.#owner=owner;this.#generation=generation;this.#key=key;this.#keyID=keyID;}
  static async open({databaseName='chrono-e2ee-v1',owner,generation,externalKey}) {
    if(typeof window!=='undefined') fail();
    if(!validOwner(databaseName)||!validOwner(owner)||!validCount(generation)||generation===0) fail();
    // Generate outside the transaction; no asynchronous crypto may auto-commit it.
    if(externalKey && (!(externalKey instanceof CryptoKey)||externalKey.extractable||externalKey.type!=='secret'||externalKey.algorithm.name!=='AES-GCM'||externalKey.algorithm.length!==256||!externalKey.usages.includes('encrypt')||!externalKey.usages.includes('decrypt'))) fail();
    const proposed=externalKey??await crypto.subtle.generateKey({name:'AES-GCM',length:256},false,['encrypt','decrypt']);
    const keyID=crypto.randomUUID();
    const proofIV=crypto.getRandomValues(new Uint8Array(12));
    const proofText=encoder.encode('chrono-protocol vault key proof v1');
    const proofCipher=await crypto.subtle.encrypt({name:'AES-GCM',iv:proofIV,
      additionalData:binding(owner,generation,'key-proof',keyID,0),tagLength:128},proposed,proofText);
    const open=indexedDB.open(databaseName,1);
    open.onupgradeneeded=()=>{const db=open.result;db.createObjectStore('heads');db.createObjectStore('keys');const rows=db.createObjectStore('records');rows.createIndex('scope','scope');};
    const db=await request(open),state={closed:false};connections.set(db,state);
    db.onversionchange=()=>{state.closed=true;db.close();};db.onclose=()=>{state.closed=true;};
    try {
      const tx=writeTransaction(db,['heads','keys']),done=complete(tx);
      let result;
      const heads=tx.objectStore('heads'),keys=tx.objectStore('keys'),read=heads.get(owner);
      read.onsuccess=guarded(tx,()=>{
        const old=read.result;
        if(old && old.generation!==generation) {stop(tx,new VaultError('stale_generation'));return;}
        if(old && !old.revoked) {
          if(Boolean(old.externalKey)!==Boolean(externalKey)){stop(tx,new VaultError('stale_generation'));return;}
          if(old.externalKey){result={key:externalKey,keyID:old.keyID,proofIV:old.proofIV,proofCipher:old.proofCipher};return;}
          const readKey=keys.get([owner,generation]);
          readKey.onsuccess=guarded(tx,()=>{if(!readKey.result){stop(tx,new VaultError('stale_generation'));return;}result={key:readKey.result,keyID:old.keyID,proofIV:old.proofIV,proofCipher:old.proofCipher};});
        } else {
          heads.put({generation,revision:0,uses:0,keyID,externalKey:Boolean(externalKey),proofIV,proofCipher},owner);if(!externalKey)keys.add(proposed,[owner,generation]);result={key:proposed,keyID,proofIV,proofCipher};
        }
      });
      await done;
      if(!result || result.key.extractable || result.key.type!=='secret' || result.key.algorithm.name!=='AES-GCM'||result.key.algorithm.length!==256||!result.key.usages.includes('encrypt')||!result.key.usages.includes('decrypt')) fail();
      const verified=new Uint8Array(await crypto.subtle.decrypt({name:'AES-GCM',iv:result.proofIV,
        additionalData:binding(owner,generation,'key-proof',result.keyID,0),tagLength:128},result.key,result.proofCipher));
      try {if(verified.length!==proofText.length||verified.some((v,i)=>v!==proofText[i]))fail();}
      finally{verified.fill(0);}
      assertConnection(db);
      return new BrowserVault(db,owner,generation,result.key,result.keyID);
    } catch(e) {db.close();throw e;}
  }
  #check(head) {
    if(this.#closed) fail('closed');assertConnection(this.#db);
    if(!head||head.revoked||head.generation!==this.#generation||head.keyID!==this.#keyID) fail('stale_generation');
    if(!validCount(head.revision)||!validCount(head.uses)||head.uses>1_000_000) fail();
  }
  async #head() {
    if(this.#closed) fail('closed');
    const tx=transaction(this.#db,'heads'),done=complete(tx);
    // Observe request and transaction rejection together, including readonly aborts.
    const [head]=await Promise.all([request(tx.objectStore('heads').get(this.#owner)),done]);
    this.#check(head);return head;
  }
  async revision() {return (await this.#head()).revision;}
  /** Encrypt first; then one IDB transaction atomically CAS-commits next state,
   * new outbox rows and history. Caller dispatches only after this resolves. */
  async commit({expectedRevision,state,outbox=[],history=[],deleteOutbox=[],signal}) {
    abort(signal);
    if(this.#closed) fail('closed');assertConnection(this.#db);
    if(!validCount(expectedRevision)||!(state instanceof Uint8Array)||state.length===0||state.length>32*1024*1024||!Array.isArray(outbox)||!Array.isArray(history)) fail();
    const inputs=[{kind:'state',id:'current',bytes:state},...outbox.map(x=>({...x,kind:'outbox'})),...history.map(x=>({...x,kind:'history'}))];
    const ids=new Set();let size=0;
    for(const row of inputs){if(!validID(row.id)||!(row.bytes instanceof Uint8Array)||row.bytes.length>32*1024*1024||ids.has(row.kind+':'+row.id)) fail();ids.add(row.kind+':'+row.id);size+=row.bytes.length;}
    if(!Array.isArray(deleteOutbox))fail();
    deleteOutbox=Array.from(deleteOutbox);
    if(deleteOutbox.some(id=>!validID(id)||ids.has('outbox:'+id))||new Set(deleteOutbox).size!==deleteOutbox.length) fail();
    if(inputs.length+deleteOutbox.length>256||size>64*1024*1024) fail();
    for(const row of inputs) row.bytes=new Uint8Array(row.bytes);
    try {
    const head=await this.#head();if(head.revision!==expectedRevision) fail('revision_conflict');
    if(head.uses+inputs.length>1_000_000) fail('key_rotation_required');
    const revision=expectedRevision+1;if(!Number.isSafeInteger(revision)) fail('revision_exhausted');
    const sealed=[];
    for(const row of inputs) {
      abort(signal);this.#check(head);
      const iv=crypto.getRandomValues(new Uint8Array(12)),copy=row.bytes;
      try {const ciphertext=await crypto.subtle.encrypt({name:'AES-GCM',iv,additionalData:binding(this.#owner,this.#generation,row.kind,row.id,revision),tagLength:128},this.#key,copy);
        sealed.push({scope:[this.#owner,this.#generation],kind:row.kind,id:row.id,revision,iv,ciphertext});
      } finally {copy.fill(0);}
    }
    abort(signal);this.#check(head);
    const tx=writeTransaction(this.#db,['heads','records']),done=complete(tx);
    const cancel=()=>stop(tx,new VaultError('cancelled'));signal?.addEventListener('abort',cancel,{once:true});
    try {
      const heads=tx.objectStore('heads'),rows=tx.objectStore('records'),read=heads.get(this.#owner);
      read.onsuccess=guarded(tx,()=>{
        const current=read.result;
        if(this.#closed||!current||current.revoked||current.generation!==this.#generation||current.keyID!==this.#keyID) {stop(tx,new VaultError('stale_generation'));return;}
        if(current.revision!==expectedRevision) {stop(tx,new VaultError('revision_conflict'));return;}
        for(const id of deleteOutbox)rows.delete([this.#owner,this.#generation,'outbox',id]);
        for(const row of sealed) rows.put(row,[this.#owner,this.#generation,row.kind,row.id]);
        heads.put({...current,revision,uses:current.uses+sealed.length},this.#owner);
      });
      await done;return revision;
    } finally {signal?.removeEventListener('abort',cancel);}
    } finally {for(const row of inputs) row.bytes.fill(0);}
  }
  /** Remove only authenticated acknowledged sends, without re-encrypting MLS state.
   * This does not advance the cryptographic state revision. */
  async acknowledgeOutbox({expectedRevision,ids,signal}) {
    abort(signal);
    if(!validCount(expectedRevision)||!Array.isArray(ids)||ids.length===0||ids.length>256||
       ids.some(id=>!validID(id))||new Set(ids).size!==ids.length) fail();
    const selected=Array.from(ids);
    if(this.#closed) fail('closed');
    const tx=writeTransaction(this.#db,['heads','records']),done=complete(tx);
    const cancel=()=>stop(tx,new VaultError('cancelled'));
    signal?.addEventListener('abort',cancel,{once:true});
    try {
      const read=tx.objectStore('heads').get(this.#owner);
      read.onsuccess=guarded(tx,()=>{
        const head=read.result;this.#check(head);
        if(head.revision!==expectedRevision) fail('revision_conflict');
        const rows=tx.objectStore('records');
        for(const id of selected) rows.delete([this.#owner,this.#generation,'outbox',id]);
      });
      await done;return expectedRevision;
    } finally {signal?.removeEventListener('abort',cancel);}
  }
  async read(kind,id='current') {
    if(!['state','outbox','history'].includes(kind)||!validID(id)) fail();
    const head=await this.#head(),tx=transaction(this.#db,'records'),done=complete(tx);
    const [row]=await Promise.all([request(tx.objectStore('records').get([this.#owner,this.#generation,kind,id])),done]);
    if(!row) {await this.#head();return null;}
    if(!validCount(row.revision)||row.revision>head.revision||(kind==='state'&&row.revision!==head.revision)||row.kind!==kind||row.id!==id||JSON.stringify(row.scope)!==JSON.stringify([this.#owner,this.#generation])) fail('record_rejected');
    const result=new Uint8Array(await crypto.subtle.decrypt({name:'AES-GCM',iv:row.iv,additionalData:binding(this.#owner,this.#generation,kind,id,row.revision),tagLength:128},this.#key,row.ciphertext));
    try {const after=await this.#head();if(kind==='state'&&after.revision!==head.revision)fail('revision_conflict');return result;}
    catch(e){result.fill(0);throw e;}
  }
  /** Revoke this owner generation and erase its key/records. Other open handles
   * fail their persisted generation checks. UI must also discard its own copies. */
  async revoke(nextGeneration=this.#generation+1) {
    if(!validCount(nextGeneration)||nextGeneration<=this.#generation)fail();
    await this.#head();this.#closed=true;
    try {
    const tx=writeTransaction(this.#db,['heads','keys','records']),done=complete(tx);
    const heads=tx.objectStore('heads'),read=heads.get(this.#owner);
    read.onsuccess=guarded(tx,()=>{
      const current=read.result;if(!current||current.generation!==this.#generation||current.keyID!==this.#keyID){stop(tx,new VaultError('stale_generation'));return;}
      // Remove the head: a separate tombstone prevents old-generation reopen.
      heads.put({generation:nextGeneration,revision:0,uses:0,keyID:crypto.randomUUID(),revoked:true},this.#owner);
      tx.objectStore('keys').delete([this.#owner,this.#generation]);
      const cursor=tx.objectStore('records').index('scope').openCursor(IDBKeyRange.only([this.#owner,this.#generation]));
      cursor.onsuccess=guarded(tx,()=>{if(cursor.result){cursor.result.delete();cursor.result.continue();}});
    });
    await done;
    } finally {this.#db.close();this.#key=null;}
  }
  async listIDs(kind,{limit=100}={}) {
    if(!['outbox','history'].includes(kind)||!Number.isInteger(limit)||limit<1||limit>1000)fail();
    await this.#head();const tx=transaction(this.#db,'records'),done=complete(tx),ids=[];
    const range=IDBKeyRange.bound([this.#owner,this.#generation,kind],[this.#owner,this.#generation,kind,[]]);
    const cursor=tx.objectStore('records').openKeyCursor(range);
    cursor.onsuccess=()=>{if(cursor.result&&ids.length<limit){ids.push(cursor.result.primaryKey[3]);cursor.result.continue();}};
    await done;await this.#head();return ids;
  }
  close(){this.#closed=true;this.#db.close();this.#key=null;}
}
