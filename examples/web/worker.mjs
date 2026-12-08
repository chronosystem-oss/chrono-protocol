/*
 * chrono-protocol
 * worker.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import {initialize} from '/sdk/src/index.js';
import {runDummyConversation} from './conversation.mjs';
// This worker exists for one run only. Termination discards ephemeral state.
try {
    await initialize();
    postMessage({ok:true, summary:runDummyConversation()});
} catch { postMessage({ok:false, summary:'Demo failed. No private details logged.'}); }
