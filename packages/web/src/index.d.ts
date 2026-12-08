/*
 * chrono-protocol
 * index.d.ts
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

export class MlsError extends Error { readonly status: number; constructor(status: number); }
export interface Evaluation { readonly metadata: Uint8Array; readonly state: Uint8Array; }
/** Worker only. Initialize verified local wasm-bindgen artifacts. */
export function initialize(options?: unknown): Promise<void>;
/** Provisional output; caller must durably adopt it before dispatch. */
export function evaluateSeparate(metadata: Uint8Array, state?: Uint8Array): Evaluation;
export {sealMedia, openMedia, randomMediaKey} from './media.js';
export {BrowserVault, VaultError} from './vault.js';

export type {VaultErrorCode} from './vault.js';
