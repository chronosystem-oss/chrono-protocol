/*
 * chrono-protocol
 * check.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

// Run after starting serve.mjs. Uses the locked SDK development Playwright.
import assert from 'node:assert/strict';
import {chromium} from '../../packages/web/node_modules/playwright/index.mjs';
const browser=await chromium.launch({headless:true});
try {
    const page=await browser.newPage();
    await page.goto('http://127.0.0.1:8787');
    const logs=[];
    page.on('console',message=>logs.push(message.text()));
    const conversation=page.getByRole('button',{name:'Run encrypted conversation'});
    const features=page.getByRole('button',{name:'Run security features'});
    for(let attempt=0;attempt<2;attempt++) {
        await conversation.click();
        await page.getByRole('status').filter({hasText:'Session established'}).waitFor({timeout:30000});
        assert.equal(await conversation.isEnabled(),true);
        assert.match(await page.getByRole('status').textContent(),/tamper, replay and routing rejected/);
    }
    // Security features: six fixed step lines on screen and in the console, then a fixed summary.
    for(let attempt=0;attempt<2;attempt++) {
        const before=logs.length;
        await features.click();
        await page.getByRole('status').filter({hasText:'Security features verified'}).waitFor({timeout:30000});
        assert.equal(await features.isEnabled(),true);
        assert.equal(await conversation.isEnabled(),true);
        const items=await page.locator('#feature-log li').allTextContents();
        assert.deepEqual(items.map(line=>line.slice(0,4)),['1/6 ','2/6 ','3/6 ','4/6 ','5/6 ','6/6 ']);
        const printed=logs.slice(before).filter(line=>line.startsWith('[chrono-example] '));
        assert.deepEqual(printed.map(line=>line.slice(17)),items);
        // No step line may carry a digit run (safety number) or a byte array (key/state/ciphertext).
        for(const line of items) assert.doesNotMatch(line,/[0-9]{6,}|\[[0-9]/);
    }
    const featureLines=await page.locator('#feature-log li').allTextContents();
    // Deterministically keep a run in flight while dispatching the lifecycle
    // events used by bfcache. Crypto correctness is checked above with real Workers.
    const lifecycle=await browser.newPage();
    await lifecycle.addInitScript(() => {
        globalThis.demoWorkers=[];globalThis.demoTimers=[];
        const schedule=globalThis.setTimeout, clear=globalThis.clearTimeout;
        globalThis.setTimeout=(callback,delay,...args)=>{
            const id=schedule(callback,delay,...args);
            if(delay===30000) demoTimers.push({id,callback,cleared:false});
            return id;
        };
        globalThis.clearTimeout=id=>{
            for(const timer of demoTimers) if(timer.id===id) timer.cleared=true;
            clear(id);
        };
        globalThis.Worker=class {
            constructor() {
                if(globalThis.demoWorkerThrows) throw new DOMException('Blocked','SecurityError');
                demoWorkers.push(this);this.terminated=false;
            }
            terminate(){this.terminated=true;}
        };
    });
    await lifecycle.goto('http://127.0.0.1:8787');
    const checks=await lifecycle.evaluate(()=>{
        const button=document.querySelector('button'),status=document.querySelector('[role=status]');
        button.click();button.onclick();
        const old=demoWorkers[0],message=old.onmessage,error=old.onerror,timer=demoTimers[0];
        const duplicateBlocked=demoWorkers.length===1 && button.disabled;
        window.dispatchEvent(new PageTransitionEvent('pagehide',{persisted:true}));
        window.dispatchEvent(new PageTransitionEvent('pageshow',{persisted:true}));
        const restored=old.terminated && timer.cleared && !button.disabled && status.textContent.startsWith('Demo paused.');
        button.click();
        const fresh=demoWorkers[1],current=status.textContent;
        message({data:{log:'stale step'}});message({data:{summary:'stale result'}});error();timer.callback();
        const staleIgnored=status.textContent===current && button.disabled && !fresh.terminated && document.querySelectorAll('#feature-log li').length===0;
        fresh.onmessage({data:{summary:'Session established · dummy lifecycle completion'}});
        const completed=fresh.terminated && !button.disabled && demoTimers[1].cleared;
        globalThis.demoWorkerThrows=true;button.click();
        const constructorRecovered=!button.disabled && status.textContent.startsWith('Worker failed.');
        globalThis.demoWorkerThrows=false;button.click();
        const retryStarted=demoWorkers.length===3 && button.disabled;
        window.dispatchEvent(new PageTransitionEvent('pagehide',{persisted:false}));
        const allStopped=demoWorkers.every(w=>w.terminated) && demoTimers.every(t=>t.cleared);
        return {duplicateBlocked,restored,staleIgnored,completed,constructorRecovered,retryStarted,allStopped};
    });
    for(const [name,value] of Object.entries(checks)) assert.equal(value,true,name);
    console.log(JSON.stringify({example:'web',runs:2,featureRuns:2,featureLines,lifecycle:checks,passed:true}));
} finally {await browser.close();}
