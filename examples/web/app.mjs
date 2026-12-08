/*
 * chrono-protocol
 * app.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

const [run, features] = document.querySelectorAll('button');
const status = document.querySelector('[role=status]');
const steps = document.querySelector('#feature-log');
let active;
function setBusy(busy) { run.disabled = busy; features.disabled = busy; }
function finish(task, message) {
    // A terminated worker or an old timeout must not mutate a newer run.
    if (active !== task) return;
    active = undefined;
    clearTimeout(task.timer);
    if (task.worker) {
        task.worker.onmessage = null; task.worker.onerror = null;
        task.worker.terminate();
    }
    status.textContent = message; setBusy(false);
}
function start(script, message, failure) {
    if (active) return;
    setBusy(true); status.textContent = message; steps.replaceChildren();
    const task = {worker: undefined, timer: undefined}; active = task;
    try {
        task.worker = new Worker(script, {type:'module'});
        task.timer = setTimeout(() => finish(task, 'Demo timed out. Retry to create fresh identities.'), 30000);
        task.worker.onmessage = event => {
            // Step lines are fixed text with counts only; they never carry keys or state.
            if (typeof event.data?.log === 'string') {
                if (active !== task) return;
                const item = document.createElement('li'); item.textContent = event.data.log;
                steps.append(item); console.info(`[chrono-example] ${event.data.log}`);
                return;
            }
            finish(task, typeof event.data?.summary === 'string' ? event.data.summary : failure);
        };
        task.worker.onerror = () => finish(task, 'Worker failed. Check local SDK preparation.');
    } catch { finish(task, 'Worker failed. Check local SDK preparation.'); }
}
run.onclick = () => start('./worker.mjs', 'Establishing a local encrypted session…',
    'Demo failed. No private details logged.');
features.onclick = () => start('./features-worker.mjs', 'Checking security features on fresh identities…',
    'Security features failed. No private details logged.');
window.addEventListener('pagehide', () => {
    if (active) finish(active, 'Demo paused. Run again to create fresh identities.');
});
