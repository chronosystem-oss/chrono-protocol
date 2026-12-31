/* Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 * Isolated, unaudited PoC ABI. Not a production encryption SDK. */
#ifndef SAFETAP_MLS_H
#define SAFETAP_MLS_H
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct StMlsBuffer {
    uint8_t *ptr;
    size_t len;
} StMlsBuffer;

/* Input is UTF-8 JSON, not NUL terminated. The caller owns readable input for
 * the entire synchronous call. NULL/0 returns an invalid-input JSON response.
 * NULL/nonzero, zero length or >128 MiB are rejected without dereferencing.
 * A non-NULL pointer must still reference `len` readable bytes; length checks
 * cannot validate arbitrary foreign pointers. Calls never retain `input`.
 *
 * Output is owned UTF-8 JSON, not NUL terminated. It may contain secret state,
 * plaintext and epoch authenticator. Do not log/cache outside encrypted owner
 * storage. Copy/decode before freeing. Every returned nonempty buffer must be
 * passed UNCHANGED to st_mls_free exactly once, on the same loaded library.
 * Neither caller allocation nor modified/subsliced buffers may be freed here.
 */
StMlsBuffer st_mls_evaluate(const uint8_t *input, size_t len);

/* sign_pairwise_transition: body is <=16384 bytes of strict typed JSON with
 * {confirmation:{operation_id,actor_head_id,plan,old_roster},now_milliseconds}.
 * Validates exact plan/old roster/current actor credential+head and admission
 * expiry, recomputes all digests, returns signature only. Does not authenticate
 * the old private ratchet state or supply the other participant's consent. */
/* sign_pairwise_identity: body is <=4096 bytes of strict typed JSON containing
 * statement (the fixed public ratchet identity codec), account_signature (64B),
 * now_milliseconds. Requires a matching bound Snapshot and Account ownership
 * signature; returns only the head signature, no secret state/key export. */

/* NULL/0 is a no-op. Any other pointer/length must be an original live returned
 * buffer. No concurrent use or double free. Buffer contents are zeroized before
 * release; copies in caller/SDK/allocator are NOT guaranteed erased. */
void st_mls_free(StMlsBuffer buffer);

/* Same operation/crypto/wire profile, with secret snapshot outside JSON.
 * Metadata JSON must omit state entirely. Raw state <=32MiB; NULL/0 is used
 * for stateless operations. JSON response never contains state. Treat both
 * returned buffers as secret; copy then free the unchanged complete result. */
typedef struct StMlsEvaluation {
    StMlsBuffer response;
    StMlsBuffer state;
} StMlsEvaluation;
/* Activation-specific operations sign_activation_ownership and
 * sign_activation_finalize take body as a <=4096-byte UTF-8 typed JSON plan:
 * {binding:<activation.rs exact fields>, challenge:[bytes],
 * now_milliseconds:<u64>}. They require a bound new-epoch snapshot and return
 * signature only. Every challenge byte is reconstructed from the durable
 * expected binding; no general arbitrary-bytes signing operation exists.
 * Domains are distinct from enrollment and each other. */
/* verify_key_confirmation status0 validates the supplied key's signature over
 * operation/identity-id/roster digest, not credential ownership by itself. Bind
 * the key to the authenticated identity and compare the trusted displayed roster.
 * The credential input is syntactically checked; it is not directly signed. */
/* safety_number and verify_safety_qr read no state. body is a <=8192-byte JSON
 * {version:1, local:{id:[16], keys:[[32],...]}, peer:{...}, scanned?:[65]}
 * (account id and active-device Ed25519 public keys). safety_number returns
 * wire = 60 ASCII digits (same on both sides) and authenticator = the 65-byte
 * QR payload (version || own fingerprint[32] || peer fingerprint[32]).
 * verify_safety_qr compares the peer's scanned QR crosswise in constant time and
 * returns wire = [1] on match, [0] on mismatch; a wrong length or version is
 * status 1. */
StMlsEvaluation st_mls_evaluate_separate(const uint8_t *metadata, size_t metadata_len,
                                        const uint8_t *state, size_t state_len);
/* Do not free children separately and then free this result. */
void st_mls_free_separate(StMlsEvaluation value);

/* Roster groups (roster_*) hold up to 1000 members including the caller. Their
 * Commits (wire of roster_open/add/remove/update, input of
 * roster_receive_control) and Welcomes may take up to 4 MiB; every other wire,
 * KeyPackage and body keeps the 1 MiB bound. */

/* One state holds up to 2048 two-member and roster groups together (256 before
 * 1.39.0). group_inspect (1.39.0) takes a 16-byte group_id and returns revision
 * and groups with that one two-member group, like inspect_groups; in a parts
 * container it needs only the core and that group's part. */

/* Optional binary message API (1.4.0). Metadata is a JSON object containing
 * operation and, where required, binding and group_id. Omit state, body and
 * wire entirely. Supply a nonempty state as for st_mls_evaluate_separate.
 * payload (<=1 MiB) is body for send/send_bound/group_send_bound or wire for
 * receive/receive_bound/group_receive_bound. NULL/0 denotes an empty body.
 * All input ranges stay immutable and readable for the synchronous call.
 *
 * On success the JSON response has wire:[] or plaintext:[] as a marker for
 * the raw output in payload. Neither marker is present for a control-only
 * result. On failure only response carries data. Preserve normal validation
 * and atomically commit next state, history and outbox before dispatch.
 * Treat all outputs as secret. Free the entire result once, never its parts. */
typedef struct StMlsMessage {
    StMlsBuffer response;
    StMlsBuffer state;
    StMlsBuffer payload;
} StMlsMessage;
StMlsMessage st_mls_evaluate_message(const uint8_t *metadata, size_t metadata_len,
                                    const uint8_t *state, size_t state_len,
                                    const uint8_t *payload, size_t payload_len);
void st_mls_free_message(StMlsMessage value);

#ifdef __cplusplus
}
#endif
#endif
