/*
 * chrono-protocol
 * media.d.ts
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

/** STMEDIA1 attachment format; max10MiB; binding/digest come from an authenticated MLS manifest. */
export function sealMedia(input: Blob | Uint8Array, key: Uint8Array, binding: Uint8Array, options?: {signal?: AbortSignal}): Promise<{ciphertext: Blob; digest: Uint8Array}>;
/** Returns no plaintext until digest, MACs, FINAL and exact length/EOF verify. */
export function openMedia(input: Blob | Uint8Array, key: Uint8Array, binding: Uint8Array, expectedLength: number, expectedDigest: Uint8Array, options?: {signal?: AbortSignal}): Promise<Blob>;
export function randomMediaKey(): Promise<Uint8Array>;
