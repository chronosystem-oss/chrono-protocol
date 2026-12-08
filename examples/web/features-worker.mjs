/*
 * chrono-protocol
 * features-worker.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/11/07.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {initialize} from '/sdk/src/index.js';
import {runSecurityFeatures} from './features.mjs';
// One run per worker. Only fixed step lines leave the worker; state never does.
try {
    await initialize();
    const summary = runSecurityFeatures(line => postMessage({log: line}));
    postMessage({ok:true, summary});
} catch { postMessage({ok:false, summary:'Security features failed. No private details logged.'}); }
