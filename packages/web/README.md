# chrono-protocol — Web / WASM

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.md)
<!-- doc-languages:end -->

Pre-release, worker-only MLS, binary attachments and encrypted IndexedDB storage.
This is a library, not a complete identity/relay service or chat UI. No public npm
release has been made. The browser suite (worker protocol, encrypted vault with strict durability, media)
passes in Playwright's Chromium, Firefox and WebKit engines; Safari and Firefox
products and mobile browsers are not yet claimed.

| API | Responsibility |
| --- | --- |
| `initialize`, `evaluateSeparate` | Shared Rust/OpenMLS evaluator with pinned keys, bound messages and replay checks |
| `sealMedia`, `openMedia`, `randomMediaKey` | Native-compatible STMEDIA1 attachments using libsodium 1.0.22 secretstream |
| `BrowserVault.open` | Owner/generation-scoped AES-256-GCM storage with non-extractable CryptoKey |
| `commit`, `read`, `revision` | Encrypt, then atomically CAS-commit state/outbox/history in IndexedDB |
| `listIDs`, `acknowledgeOutbox` | Bounded lexical IDs; strict atomic ACK deletion without state re-encryption |
| `VaultError.code` | Distinguish cancellation, revision conflict, stale generation, quota and storage failures |
| `revoke`, `close` | Reject old handles; revoke/delete a generation's key and encrypted records |

## Worker usage

```js
import {initialize,evaluateSeparate,BrowserVault} from '@chronosystem-oss/chrono-protocol';
await initialize();
// Authenticate the owner first. unlockedKey is an app-supplied non-extractable
// AES-256-GCM CryptoKey; its unlock/recovery mechanism belongs to the app.
const vault = await BrowserVault.open({owner:'env1.account.device',generation:1,
  externalKey:unlockedKey});
const revision = await vault.revision(); // Capture BEFORE reading/evaluating.
const current = await vault.read('state');
const prepared = evaluateSeparate(requestJSONBytes,current ?? new Uint8Array());
// For a state-transition operation only (read-only operations return empty state):
await vault.commit({expectedRevision:revision,state:prepared.state,
  outbox:[{id:logicalMessageID,bytes:prepared.metadata}],history:[]});
// Only now may the host send the staged outbox data.
```

Returned MLS state is private binary data. Empty state means no replacement.
Derive the owner only from an authenticated session, never a URL or route parameter.
Use session/admission generation fences and discard old async/UI results on logout.
Host admission, public-key/device pins, native prepared-state rules, transport
security, authenticated ACKs and synchronization remain required. The vault CAS
counter is not a replacement for the MLS protocol's own revision/epoch contract.
The library performs no application network IO. Browser-window execution is
rejected; use a dedicated module Worker. Serve executable assets over HTTPS.

## Attachments

Images, videos and files are opaque binary content. No transcoding/filename trust
is implied. Maximum plaintext size is 10MiB, matching the native media limit;
records use 1MiB chunks and the exact STMEDIA1 framing/associated data. Obtain the
65-byte binding, 32-byte key, expected plaintext length and ciphertext SHA256 from
an authenticated MLS attachment manifest. Do not trust unauthenticated download
metadata. No plaintext Blob is returned until digest, every MAC, FINAL, exact
length and EOF all pass. Cancellation/failure publishes no plaintext result.
Web archive/history backup streaming is not implemented by these media APIs.

## Key and storage boundaries

With `externalKey`, the vault never stores the supplied key in IndexedDB; the host
must unlock/provide a dedicated owner/generation key on reopening. An authenticated
key-check record rejects an incorrect unlock key before a vault handle is returned. Without it, a non-extractable AES key is
persisted as a CryptoKey in IndexedDB for convenience. Non-extractability prevents
raw export through the API; it is not hardware/Keychain isolation or protection
against XSS, malicious same-origin code or a stolen complete browser profile.

Records authenticate owner, generation, kind, logical ID and revision as AAD.
One read/write transaction checks the current generation/revision and commits all
state/outbox/history changes. Concurrent stale writes, successful early cancellation and storage
abort leave the prior committed data intact. Revoke removes the old key/rows and
persists a higher-generation tombstone; the next authorized session uses that new
generation. No automatic plaintext/localStorage fallback or eviction is performed.

Limits: 32MiB per record, 64MiB and 256 records/deletions per commit; storage-key use
is capped at 1,000,000 committed encrypted records. Key rotation/migration before
that cap belongs to the host; revoke deletes data and is not a history migration.
`listIDs` is bounded to 1,000 lexical IDs, not chronological sorting. IndexedDB
quota/eviction, backups and loss recovery need host handling. Complete DB rollback
cannot be detected without an independent server/device anchor. Losing storage
must trigger authenticated recovery/re-enrollment, not reuse of an old identity.

Rust bridge input/output allocations and sodium stream state are cleared on
release. This does not guarantee erasure of every MLS intermediate: upstream-library and
serialization/deserialization temporaries may remain. Current Rust sources also
wipe owned sending Operation bodies on Drop, including early errors. Current Rust
sources wipe shared storage bytes on final-reference release; live snapshots
retain their bytes. These current-source changes must not be assumed present in
previously bundled WASM artifacts. JS, immutable Blob, JVM/Swift and upstream-wrapper copies are
not guaranteed erasable. Keep workers/private buffers short-lived and drop the
host's key/data references on logout; never log inputs, snapshots or plaintext.

## Build and tests

Use `scripts/build_web_package.py` from the repository root with a complete notice
inventory and exact wasm-bindgen CLI 0.2.129. It builds the pinned Rust compiler,
bundles exact reviewed sodium JS dependencies, retains their licenses and writes
an ignored local npm tarball. Publication remains disabled with `private:true`.

```sh
wasm-bindgen .cache/package-target/wasm32-unknown-unknown/release/chrono_protocol_web.wasm \
  --target web --out-dir packages/web/wasm
cd packages/web
npm ci --ignore-scripts
npm test
npm run test:types
npm run test:browser
CHRONO_NATIVE_INTEROP=/absolute/path/to/chrono_mls_interop npm run test:native
CHRONO_NATIVE_MEDIA=/absolute/path/to/chrono_media_interop npm run test:media-native
```

Browser tests warm the assets, then disable networking and verify message/media
operations, encrypted persistence/reopen, non-extractable and external keys, owner
isolation, single-winner CAS, cancellation, storage rollback and revocation. Native
media tests exchange STMEDIA1 bytes in both directions. Dummy state is cleaned up.
Verify detached release signatures using a separately pinned public key before
installation; npm integrity/provenance and publisher signatures have distinct roles.

Readonly storage failures reject the API promise without leaving a separate
unhandled transaction rejection. Failure-injection tests verify both head and
record reads and preserve committed state. Generated npm packages include all
seven README locales; cross-guide links point at the matching source tag and
remain future references until that source is published.

## Durable writes, cancellation and ACK cost

Key creation, state commit, ACK deletion and revocation require IndexedDB
`durability: 'strict'`, checked on the created transaction. Unsupported durability
rejects with `durability_unavailable`; there is no relaxed fallback. This reduces
OS-crash/power-loss exposure before dispatch; it does not prevent eviction,
complete database rollback or device loss. Independent recovery remains required.
See the [IndexedDB specification](https://www.w3.org/TR/IndexedDB/).

`VaultError.code` is a sanitized machine-readable recovery category:
`revision_conflict` requires reload/re-evaluation; `stale_generation` or `closed`
requires a current admitted handle; `quota_exceeded` requires storage handling;
`storage_error` and `aborted` require reconciliation/retry. Invalid arguments use
`invalid_input`; exhausted key/revision budgets use `key_rotation_required` and
`revision_exhausted`; record metadata rejection uses `record_rejected`.
WebCrypto authentication failures retain their native errors. Do not send or
publish provisional results after any failed commit.

Cancellation uses `cancelled` with error name `AbortError` when abort succeeds.
Once a transaction is committing, cancellation cannot undo it: its actual
complete/abort result wins. A late cancellation produces no global exception.
Synchronous failures inside storage callbacks also reject the operation and
roll back the transaction instead of escaping to the Worker global scope.

After the host authenticates an ACK, call
`acknowledgeOutbox({expectedRevision, ids, signal})`. It accepts 1–256 unique IDs,
snapshots the list, checks owner/generation/key/revision in one strict transaction,
and deletes only those outbox rows. Missing rows are harmless. It returns the
unchanged revision and preserves state ciphertext, history and key-use count;
concurrent ACKs can succeed at the same revision. A newer state commit causes a
revision conflict; re-read and reconcile before retrying. Existing
`commit({..., deleteOutbox})` remains supported for combined state transitions.
The ACK-only API performs zero state encryption/copying. End-to-end timing depends
on the state size, storage and browser; no throughput guarantee is implied.

MLS evaluation remains synchronous inside a Worker/Swift actor/JNI caller.
Cancelling a host Task or interrupting its thread does not stop native MLS work.
Discard stale results using current admission/operation generation and atomically
adopt results with CAS before network/UI publication. No Swift/Android native
cancellation behavior is changed by this Web storage fix.

`evaluateSeparate` throws `MlsError` with the numeric native `status` on an MLS
rejection. Invalid JavaScript buffer shapes remain `TypeError`. For example,
tamper/replay/authenticated-routing rejection uses native status 3; malformed
metadata uses status 1. Tests check the rejection class and expected status rather
than accepting any exception as proof of cryptographic validation.

Native media/archive stage cleanup and opaque-ID rules are documented in the
[native integration guide](../../docs/USAGE.md#native-staging-cleanup-and-opaque-ids).
Stage names are not returned to the host; exclusion must cover the whole physical
directory and every process/worker that uses it, with zero live operations.
Unlink native orphan stages only: never overwrite, truncate or shred them, since
hard links may share their inode with published destinations. Check regular-file
type without following symlinks, use `unlinkat` relative to the held parent
directory FD, and never recursively delete.

External database version changes or connection closure invalidate the handle.
Subsequent reads and writes reject with `VaultError.code === 'closed'`, including
revision/read/listIDs/commit/ACK/revoke. No API implicitly reopens or recreates a
deleted database. Transactions already in progress observe their actual completion
or abort; the host must handle loss/recovery explicitly.
