/*
 * chrono-protocol
 * browser.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {resolve, sep} from 'node:path';
import assert from 'node:assert/strict';
import {chromium, firefox, webkit} from 'playwright';
// CHRONO_BROWSER_ENGINE selects the engine (default chromium); the channel applies to Chromium only.
const engines = {chromium, firefox, webkit};
const engineName = process.env.CHRONO_BROWSER_ENGINE || 'chromium';
if (!Object.hasOwn(engines, engineName)) throw new Error('CHRONO_BROWSER_ENGINE must be chromium, firefox or webkit');
const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const server = createServer(async (req, res) => {
  try {
    const route = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
    if (route === '/') { res.setHeader('Content-Type', 'text/html'); res.end('<!doctype html><title>Public dummy SDK test</title>'); return; }
    const path = resolve(root, '.' + route);
    if (!path.startsWith(root + sep)) { res.writeHead(403).end(); return; }
    res.setHeader('Content-Type', path.endsWith('.wasm') ? 'application/wasm' : 'text/javascript');
    let body=await readFile(path);
    if(path.endsWith('.js')||path.endsWith('.mjs')) {
      // Test-only ESM resolution; npm consumers normally use their bundler.
      let source=body.toString();
      source=source.replace(/(['"])libsodium-wrappers-sumo\1/g, "'/node_modules/libsodium-wrappers-sumo/dist/modules-sumo-esm/libsodium-wrappers.mjs'");
      source=source.replace(/(['"])libsodium-sumo\1/g, "'/node_modules/libsodium-sumo/dist/modules-sumo-esm/libsodium-sumo.mjs'");
      body=Buffer.from(source);
    }
    res.end(body);
  } catch { res.writeHead(404).end(); }
});
await new Promise(r => server.listen(0, '127.0.0.1', r));
let browser;
try {
  browser = await engines[engineName].launch({headless:true,channel:engineName==='chromium'?process.env.CHRONO_BROWSER_CHANNEL||undefined:undefined});
  const page = await browser.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  await page.evaluate(() => new Promise((resolve,reject)=>{
    globalThis.sdkTestWorker=new Worker('/test/browser-worker.mjs',{type:'module'});
    const timer=setTimeout(()=>reject(new Error('worker initialization timed out')),30000);
    sdkTestWorker.onmessage=event=>{clearTimeout(timer);event.data.ready?resolve():reject(new Error('worker initialization failed'));};
    sdkTestWorker.onerror=()=>{clearTimeout(timer);reject(new Error('worker initialization failed'));};
  }));
  await page.context().setOffline(true);
  const result=await page.evaluate(()=>new Promise((resolve,reject)=>{
    const worker=globalThis.sdkTestWorker;
    const timer=setTimeout(()=>{worker.terminate();reject(new Error('worker timed out'));},30000);
    worker.onmessage=event=>{clearTimeout(timer);worker.terminate();resolve(event.data);};
    worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(new Error('worker failed'));};
    worker.postMessage('run');
  }));
  await page.context().setOffline(false);
  if(!result.passed)console.log(JSON.stringify(result));
  assert.equal(result.passed,true);assert.equal(result.suites,2);assert.equal(result.vault.vaultPassed,true);assert.equal(result.mediaPassed,true);assert.equal(result.reliability.passed,true);
  const mainRejected = await page.evaluate(async () => {
    const {initialize} = await import('/src/index.js');
    try { await initialize(); return false; } catch(error) { return error instanceof Error && error.name==='Error' && error.message==='Run chrono-protocol in a dedicated Worker'; }
  });
  assert.equal(mainRejected, true);
  console.log(JSON.stringify({engine:engineName, browser:browser.version(), reliability:result.reliability, workerProtocolSuites:2, vault:result.vault, mediaPassed:true, offlineMode:true, mainThreadRejected:true, passed:true}));
} finally {
  if (browser) await browser.close();
  await new Promise(r => server.close(r));
}
