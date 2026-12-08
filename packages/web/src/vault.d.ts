/*
 * chrono-protocol
 * vault.d.ts
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

export type VaultErrorCode = 'invalid_input' | 'closed' | 'stale_generation' | 'revision_conflict' |
  'quota_exceeded' | 'storage_error' | 'aborted' | 'cancelled' | 'durability_unavailable' |
  'key_rotation_required' | 'revision_exhausted' | 'record_rejected';
/** Sanitized storage errors. Cancelled has name AbortError; inspect code for recovery. */
export class VaultError extends Error {
  readonly code: VaultErrorCode;
  constructor(code: VaultErrorCode);
}
export interface VaultRecord {id: string; bytes: Uint8Array;}
/** Worker-only encrypted IndexedDB cache. Owner admission and full-database rollback detection belong to the host. */
export class BrowserVault {
  private constructor();
  static open(options: {databaseName?: string; owner: string; generation: number; externalKey?: CryptoKey}): Promise<BrowserVault>;
  revision(): Promise<number>;
  commit(options: {expectedRevision: number; state: Uint8Array; outbox?: VaultRecord[]; history?: VaultRecord[]; deleteOutbox?: string[]; signal?: AbortSignal}): Promise<number>;
  /** Strict durable ACK deletion; requires host-authenticated ACKs. State revision is unchanged. */
  acknowledgeOutbox(options: {expectedRevision: number; ids: string[]; signal?: AbortSignal}): Promise<number>;
  read(kind: 'state' | 'outbox' | 'history', id?: string): Promise<Uint8Array | null>;
  /** Lexical opaque IDs, not chronological message order. */
  listIDs(kind: 'outbox' | 'history', options?: {limit?: number}): Promise<string[]>;
  revoke(nextGeneration?: number): Promise<void>;
  close(): void;
}
