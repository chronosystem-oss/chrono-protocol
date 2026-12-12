/*
 * chrono-protocol
 * index.js
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

let engine;
// Same bounds as the Rust FFI (MAX_REQUEST, MAX_STATE in core/e2ee-mls/ffi/src/limits.rs),
// which enforces them; checked here before wasm-bindgen copies the input.
// scripts/tests keeps the values in step.
const MAX_REQUEST = 128 * 1024 * 1024;
const MAX_STATE = 32 * 1024 * 1024;
/** Sanitized native MLS rejection; status is the C ABI status code. */
export class MlsError extends Error {
  constructor(status) {super(`MLS rejected (${status})`);this.name='MlsError';this.status=status;}
}
export async function initialize(options) {
  if (typeof window !== 'undefined') throw new Error('Run chrono-protocol in a dedicated Worker');
  const module = await import('../wasm/chrono_protocol_web.js');
  await module.default(options);
  engine = module;
}

/** Results are provisional. The host owns encrypted storage, CAS, identity pins,
 * replay protection and atomic outbox/history adoption. Never log output/state.
 * JS/wasm input and output copies are not guaranteed erased by garbage collection. */
export function evaluateSeparate(metadata, state = new Uint8Array()) {
  if (!engine) throw new Error('initialize first');
  if (!(metadata instanceof Uint8Array) || !(state instanceof Uint8Array) ||
      metadata.length === 0 || metadata.length > MAX_REQUEST || state.length > MAX_STATE) {
    throw new TypeError('invalid input bounds');
  }
  const [response, nextState] = engine.evaluateSeparate(metadata, state);
  const value = JSON.parse(new TextDecoder('utf-8', {fatal: true}).decode(response));
  if (value.status !== 0) { nextState.fill(0); throw new MlsError(value.status); }
  return {metadata: response, state: nextState};
}

export {sealMedia, openMedia, randomMediaKey} from './media.js';
export {BrowserVault, VaultError} from './vault.js';
