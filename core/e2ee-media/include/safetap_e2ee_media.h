/* Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT */
#ifndef SAFETAP_E2EE_MEDIA_H
#define SAFETAP_E2EE_MEDIA_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Experiment ABI v1: mode 0 seal/1 open; purpose 0 media/1 archive.
 * key 32B, binding 65B. Path byte strings are absolute, no NUL, <=4096B.
 * Binding environment(1B: dev1/staging2/production3) + owner16 + thread16 + logical16 + representation16.
 * Caller owns app-private paths, authenticated manifest, key storage and DB publication.
 * Crash cleanup: native transforms may leave .st-e2ee-<32 lowercase hex>.partial
 * in the destination directory, including plaintext during open. Reconcile the
 * host's operation journal on startup. Stage names are not returned to the host:
 * cleanup requires a directory-wide barrier, shared by every process/worker that
 * uses that physical private directory. Block new operations and confirm zero
 * live operations before removing orphan stages; hold exclusion until done.
 * Unlink only: never overwrite, truncate or shred stages; a hard link may share
 * their inode with an already published destination. Check regular-file type
 * without following symlinks; use unlinkat relative to the held parent directory
 * FD, never recursive deletion. Never scan shared directories or clean live IO.
 * Archive/roster IDs are opaque logical identifiers, never safe filesystem paths.
 * status: 0 verified/durably published, 1 input, 2 auth/framing reject,
 * 3 IO/uncertain (inspect immutable destination before retry), 4 exists, 5 SDK mismatch.
 * No input/output overlap; keys must never be logged. Cancellable ABI is declared below. */
int32_t st_e2ee_media_transform(uint8_t mode,uint8_t purpose,const uint8_t *key,
 const uint8_t *binding,const uint8_t *input,size_t input_len,const uint8_t *output,
 size_t output_len,uint64_t total);
int32_t st_e2ee_archive_key(const uint8_t *master,uint8_t *out);
/* Prefer this API: seal returns ciphertext SHA256; open requires authenticated expected digest.
 * digest must be 32 writable bytes on seal/readable bytes on open, no overlapping buffers. */
int32_t st_e2ee_media_transform_verified(uint8_t mode,uint8_t purpose,const uint8_t *key,
 const uint8_t *binding,const uint8_t *input,size_t input_len,const uint8_t *output,
 size_t output_len,uint64_t total,uint8_t *digest);
/* Cooperative cancel before bounded IO and atomic publication; status6 cancelled.
 * Callback/context must remain live until return. Called synchronously on native worker.
 * Nonzero cancels. No throwing, native reentry or non-thread-safe shared state.
 * Cancellation after atomic publication cannot retract a successful immutable file. */
typedef uint8_t (*st_e2ee_cancel_callback)(void *context);
int32_t st_e2ee_media_transform_verified_cancellable(uint8_t mode,uint8_t purpose,const uint8_t *key,
 const uint8_t *binding,const uint8_t *input,size_t input_len,const uint8_t *output,
 size_t output_len,uint64_t total,uint8_t *digest,st_e2ee_cancel_callback should_cancel,void *context);
/* Staged restore: never writes a plaintext archive file. Source is app-owned
 * immutable ciphertext; no-follow absolute path. All callbacks synchronously run
 * on the caller worker, context lives until return, no throw/reentry. Buffers are
 * borrowed ONLY during callback. Return 0 success,6 cancel,other storage failure.
 * begin event0 binds account/generation/operation lease. event1: thread16,
 * logical16,UTCmicrosBE8,UTF8body. event2: thread16,logical16,originalPresence1,
 * previewPresence1(255 absent),canonical private protobuf manifest. event3 original
 * chunk,event4 preview chunk (<=8192B). event5 atomically commits invisible staging
 * ONLY after FINAL+EOF+SHA+schema. event6 idempotently aborts this operation only.
 * Commit failure must leave active state unchanged. Abort is delivered even if
 * cancellation is set; never expose partial rows or log message/manifest keys. */
typedef int32_t (*st_e2ee_archive_event)(uint8_t event,const uint8_t *bytes,size_t len,void *context);
int32_t st_e2ee_archive_restore_staged(const uint8_t *key,const uint8_t *binding,
 const uint8_t *input,size_t input_len,uint64_t total,const uint8_t *digest,
 st_e2ee_archive_event event,st_e2ee_cancel_callback should_cancel,void *context);
/* Private portable history04 codec. JSON is a platform bridge, not wire.
 * mode0 canonical protobuf->JSON,mode1 strictJSON->canonicalprotobuf.
 * Input <=128KiB, live until return. Output contains private body/keys: no logs.
 * Return original live struct once to free; do not edit pointer/len or double free.
 * Validation does not establish archive authentication/owner authorization. */
typedef struct {uint8_t *ptr;size_t len;int32_t status;} StE2EEHistoryBuffer;
StE2EEHistoryBuffer st_e2ee_history_transcode(uint8_t mode,const uint8_t *input,size_t len);
StE2EEHistoryBuffer st_e2ee_history_roster_transcode(uint8_t mode,const uint8_t *input,size_t len);
void st_e2ee_history_free(StE2EEHistoryBuffer buffer);
/* STHIST04 staged restore; source is encrypted archive, no plaintext archive file.
 * Event0 begin fresh-device generation lease;1 canonical private HistoryMessage
 * protobuf;2 file-begin:threadLen1/thread/messageLen1/message/kind1/refLen1/ref/
 * presence1/expectedLengthBE8;3 filechunk<=8192;4 verified file-end;5 atomic activate;
 * 6 idempotent abort. Remote original/preview chunks are original ciphertext,
 * fully SHA/SDK-FINAL/binding checked before file-end. Draft chunks are private
 * plaintext only inside invisible staging and must be encrypted before return.
 * Same callback ownership/no-throw/non-reentry contract as old staged ABI.
 * Existing history/live-runtime restore is prohibited; use a fresh namespace. */
int32_t st_e2ee_history_restore_staged(const uint8_t *key,const uint8_t *binding,
 const uint8_t *input,size_t input_len,uint64_t total,const uint8_t *digest,
 const uint8_t *owner,size_t owner_len,st_e2ee_archive_event event,
 st_e2ee_cancel_callback should_cancel,void *context);
/* Strict STHIST05 only;04 ABI remains unchanged. Same events0..6 plus event7
 * canonical private HistoryConversation protobuf, before message/file records.
 * Roster is archive-only metadata and grants NO current send authority. */
int32_t st_e2ee_history05_restore_staged(const uint8_t *key,const uint8_t *binding,
 const uint8_t *input,size_t input_len,uint64_t total,const uint8_t *digest,
 const uint8_t *owner,size_t owner_len,st_e2ee_archive_event event,
 st_e2ee_cancel_callback should_cancel,void *context);
/* Verify STBKUP01/schema05 in place. Strict125B header is compared with the
 * owner/binding/length/digest supplied from protected completed-export metadata;
 * existing native stream verifier enforces FINAL/EOF/SHA/schema. No DB, output
 * file or plaintext callback. Same fixed ranges and synchronous cancel lifetime
 * as restore; owner must canonical lowercaseUUID32. Status0 only fully verified. */
int32_t st_e2ee_history05_verify_prepared(const uint8_t *key,const uint8_t *binding,
 const uint8_t *input,size_t input_len,uint64_t total,const uint8_t *digest,
 const uint8_t *owner,size_t owner_len,st_e2ee_cancel_callback should_cancel,void *context);
/* Private JSON manifest array, shared live/archive validator (max6 plus previews).
 * 0 valid,1 input,2 rejected. Input <=128KiB and live until return; never log keys. */
int32_t st_e2ee_attachments_verify_json(const uint8_t *input,size_t len);
/* STHIST05 export from a CONFIRMED immutable encrypted metadata snapshot plus
 * pinned immutable files. Callbacks synchronously run on caller worker; borrowed
 * output buffers/cap and out_len valid only during callback. Return0 success,
 * 6 cancel,other failure. No throw/reentry or logging. Metadata kind0 canonical
 * HistoryConversation PB,kind1 canonical HistoryMessage PB,kind2 strict JSON:
 * {thread_id,message_id,kind:1|2|3,reference:[bytes],presence:0|1|2|3}.
 * read_file receives <=8192B; set out_len=0 for strict EOF. Missing files never
 * invoke it. Metadata/file order and bytes must stay stable across both passes.
 * Plan digest is private metadata. Neither plan nor permit grants send authority.
 * Seal creates ONLY app-private ciphertext no-replace; caller must still perform
 * a current-owner journal/adoption TX before displaying/sharing it. Account
 * invalidation after final permit can leave an unpublished private orphan.
 * Status3 can mean directory sync uncertainty: reconcile, never overwrite. */
typedef struct {uint32_t conversations,messages,files;} StE2EEHistoryLayout;
typedef struct {uint64_t plaintext_length;uint8_t metadata_digest[32];int32_t status;} StE2EEHistoryExportPlan;
typedef int32_t (*st_e2ee_history_metadata)(uint8_t kind,uint32_t index,uint8_t *output,size_t cap,size_t *out_len,void *context);
typedef int32_t (*st_e2ee_history_file_read)(uint32_t index,uint8_t *output,size_t cap,size_t *out_len,void *context);
typedef int32_t (*st_e2ee_history_permit)(void *context);
StE2EEHistoryExportPlan st_e2ee_history05_measure(StE2EEHistoryLayout layout,const uint8_t *owner,size_t owner_len,
 st_e2ee_history_metadata metadata,st_e2ee_history_file_read read_file,st_e2ee_cancel_callback cancel,void *context);
int32_t st_e2ee_history05_seal(StE2EEHistoryLayout layout,const uint8_t *owner,size_t owner_len,
 const StE2EEHistoryExportPlan *plan,const uint8_t *key,const uint8_t *binding,const uint8_t *output,size_t output_len,
 st_e2ee_history_metadata metadata,st_e2ee_history_file_read read_file,st_e2ee_cancel_callback cancel,
 st_e2ee_history_permit permit,void *context,uint8_t *cipher_digest);
/* Strict STHIST06 only. All05 symbols retain meaning/ABI. Caller supplies
 * defensive byte limits explicitly; no historical server limit is inferred.
 * archive_id points to16 live nonzero bytes, identical in every06 envelope.
 * Same metadata/read/event callback shapes: metadata1 and event1 canonical06
 * envelope <=64KiB; legacy file kind4 original /5 preview reference is old
 * attachment ID UTF8, NEVER a filesystem path. Missing needs no invented key,
 * digest or local token. Included files validate domain-bound reference+role+
 * origin+measured length/digest; outer FINAL/EOF/digest gates final event5.
 * Metadata JSON shape remains thread_id,message_id,kind,reference,presence.
 * Transcode JSON <=256KiB, output private and freed by st_e2ee_history_free. */
typedef struct {uint64_t original_bytes,preview_bytes;} StE2EEHistory06Limits;
StE2EEHistoryBuffer st_e2ee_history06_transcode(uint8_t mode,StE2EEHistory06Limits limits,
 const uint8_t *input,size_t len);
StE2EEHistoryExportPlan st_e2ee_history06_measure(StE2EEHistoryLayout layout,
 const uint8_t *archive_id,StE2EEHistory06Limits limits,const uint8_t *owner,size_t owner_len,
 st_e2ee_history_metadata metadata,st_e2ee_history_file_read read_file,st_e2ee_cancel_callback cancel,void *context);
int32_t st_e2ee_history06_seal(StE2EEHistoryLayout layout,const uint8_t *archive_id,
 StE2EEHistory06Limits limits,const uint8_t *owner,size_t owner_len,
 const StE2EEHistoryExportPlan *plan,const uint8_t *key,const uint8_t *binding,const uint8_t *output,size_t output_len,
 st_e2ee_history_metadata metadata,st_e2ee_history_file_read read_file,st_e2ee_cancel_callback cancel,
 st_e2ee_history_permit permit,void *context,uint8_t *cipher_digest);
int32_t st_e2ee_history06_restore_staged(StE2EEHistory06Limits limits,const uint8_t *key,const uint8_t *binding,
 const uint8_t *input,size_t input_len,uint64_t total,const uint8_t *digest,
 const uint8_t *owner,size_t owner_len,st_e2ee_archive_event event,st_e2ee_cancel_callback cancel,void *context);
int32_t st_e2ee_history06_verify_prepared(StE2EEHistory06Limits limits,const uint8_t *key,const uint8_t *binding,
 const uint8_t *input,size_t input_len,uint64_t total,const uint8_t *digest,
 const uint8_t *owner,size_t owner_len,st_e2ee_cancel_callback cancel,void *context);
#ifdef __cplusplus
}
#endif
#endif
