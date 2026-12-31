# Using chrono-protocol components

<!-- doc-languages:start -->
**English** | [日本語](USAGE.ja.md) | [Français](USAGE.fr.md) | [Español](USAGE.es.md) | [العربية](USAGE.ar.md) | [简体中文](USAGE.zh-Hans.md) | [繁體中文](USAGE.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

2026-10-29. Local source integration guide for the pre-release candidate.
There is no published crates.io, Swift Package Manager or Maven installation
coordinate. Cargo crates retain `publish = false`. Do not invent a package version.

## Feature and responsibility matrix

| Capability | Components supply | Integrator supplies / limit |
| --- | --- | --- |
| Multi-member groups | `roster_*` operations: create with up to 1,000 members including yourself (`roster_open`), join (`roster_join`), add (`roster_add`), remove (`roster_remove`), own key update (`roster_update`), merge/clear own Commit, receive another member's Commit (`roster_receive_control`, Add/Remove only), send/receive text bytes, delete a finished or removed group (`roster_retire`). Joins and received Commits are accepted only when the MLS roster equals the roster the caller expects; every member's credential and signature key is pinned. `group_export_secret` also works for these groups | Deciding who belongs (your authentication service), ordering concurrent Commits (your delivery service), removing a member who wants to leave (another member removes them), and carrying Commits and Welcomes of up to 4 MiB: 999 invitations at once take 2.7 MB each way, more than `seal_envelope` holds. Messages keep the 1 MiB limit. Versions before 1.38.0 refuse groups above 100 members. No external joins, standalone proposals, attachments or controls in these groups |
| MLS messaging | Restricted OpenMLS profile, KeyPackage/Welcome, bound messages, epoch/control operations, read-only RFC 9420 exporter (`group_export_secret`: label 1–64 ASCII bytes, context ≤256 bytes, 16–64 byte output, current epoch, rejected while an own Commit is pending) | Authenticated account/device enrollment and peer-key validation; not arbitrary group-policy support |
| Unused KeyPackages | `inspect_key_packages` lists the stored, unconsumed KeyPackages (reference, not_before, not_after); `discard_key_packages` deletes the private keys of named ones (1–1,024 references, `expected_revision`, all or nothing). Each stored package adds about 31 KB to the 32 MiB JSON state budget | Decide which published packages are consumed, expired or withdrawn and discard them; nothing expires automatically, and a Welcome for a discarded package can no longer be joined |
| Sealed envelopes (sender hiding) | `sealed_key_rotate` takes the device's 16-byte mailbox, creates the envelope key (X-Wing, HPKE KEM 0x647a; the previous key is kept) and a fresh 32-byte mailbox access key (returned in `secret`, not kept), and returns the identity key's signature over mailbox, access key and envelope key; `sealed_key_verify` checks a peer's published key, mailbox and access key together; `seal_envelope` wraps a whole MLS message for a recipient's 16-byte mailbox (≤256 KiB); `open_envelope` opens it without changing state; `wire_routing` reads the routing binding of the opened MLS message as an unauthenticated hint for choosing the group, which `receive_bound` then authenticates. The envelope keys protect only the outer layer: whoever later obtains the current or the kept previous envelope private key can open envelopes captured while that key was in use and read the routing binding inside, which names both credentials (so the sender), the thread, the group and the message's logical and attempt ids; the body still needs the MLS group secrets. With keys rotated every 30 days this window reaches about 60 days. The `epoch` in the `receive_bound` answer is the group's current epoch after processing; it is later than the envelope's epoch when a past epoch is read after a Commit. Groups keep the message secrets of up to 3 past epochs, each for 7 days after a newer Commit made it past (measured with the device clock), so an envelope that arrives after a newer Commit still decrypts. Every group operation that writes state first drops older past epochs, even without a new Commit; the current epoch is never dropped. Past epochs in state written before this rule have no recorded time and are dropped at the next such operation. `sealed_token_request` blinds 1–20 Privacy Pass tokens (RFC 9578 type 0x0002, blind RSA 2048) for the first of at most two issuer keys, accepted only as canonical RSASSA-PSS SHA-384 SPKI with a 2048-bit modulus, and returns the requests in `wire` and the blinding state in `secret`; `sealed_token_finalize` turns the issuer's blind signatures into verified 354-byte tokens. Every `send_bound` text message carries a report tag inside the encrypted envelope: the sender's identity key signs environment, thread, both credentials, logical id and a hiding commitment to the body; `receive_bound` verifies it against the pinned peer key and returns `report_nonce` and `report_signature`, so the recipient can later show a relay who sent it something without revealing the body. Receivers of earlier versions reject messages with a tag. `send_bound_attachments` and `send_bound_control` carry no tag, and `receive_bound` accepts a text without one; an app that receives texts in envelopes, where the relay keeps no delivery record, should set aside an envelope text without attachments that has no `report_nonce` and `report_signature` | Issue and count tokens per user, redeem one token per envelope, keep the blinding state on the device until finalize, register the access key with the relay, distribute envelope keys, mailboxes and access keys, deliver envelopes without sender identity, rotate keys, and accept the weaker forward secrecy of the kept past-epoch secrets |
| State and transport | Prepared next state and ciphertext, typed framing | Atomic DB state/outbox/history + revision CAS; relay delivery/ACK/retry |
| Attachments | Authenticated stream seal/open, expected digest, owner/thread/representation binding | Secure key custody, authenticated manifest distribution, private file paths and cache policy |
| History backup | Portable codecs, encrypted stream, staged restore callbacks | Recovery-key UX/storage, DB staging, atomic activation, Files/cloud integration and retention |
| Cancellation | Cooperative native cancellation and no partial publication contracts | Off-main-thread workers, callback lifetime, operation leases, UI state and retry policy |
| Replay / stale state | Native protocol checks and pinned context contracts | Durable dedup, generation fences and rollback prevention; serialized snapshot alone is insufficient |
| iOS | C ABI, private XCFramework candidates, Swift consumer examples | Keychain/file-protection policy, app sandbox and lifecycle behavior |
| Android | Private arm64 JNI/AAR candidate and test consumer | Keystore/app storage, database/worker lifecycle; tested API 26/35 is not every-version certification |
| Web | Worker-only MLS, STMEDIA1 attachments, encrypted IndexedDB/CAS | Chromium, Firefox and WebKit engines verified with Playwright; host admission/unlock/recovery; no Web archive API, Safari/Firefox product and mobile browser acceptance pending |
| Server / Push / reporting | No complete relay, Push service or moderation UI | Authorization, metadata access, transport encryption, notification privacy and user-authorized reports |
| Experimental pairwise engines | Framing/transition contracts only | Research libsignal/Olm candidates are excluded; do not advertise them as an included engine |

## Start locally

1. Read [architecture](ARCHITECTURE.md), [security](../SECURITY.md) and
   [third-party scope](../THIRD-PARTY.md). Preserve pinned locks and upstream notices.
2. Install the pinned Rust toolchain from `rust-toolchain.toml`, Python 3.9+,
   `minisign` and a C toolchain. The README lists the non-compiling checks.
3. Build the signed, pinned sodium source into the ignored local cache and test
   only the required integration boundary:

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

These commands compile code; they are instructions, not a claim they were run
for this document. For optimized libraries follow [host reproduction](REPRODUCE-ACCEPTANCE.md)
and `scripts/build_release.sh`; on macOS explicitly select the full Xcode,
`MACOSX_DEPLOYMENT_TARGET` and the documented no-strip settings.
4. Apple: follow [package assembly and Swift import](APPLE-CANDIDATE.md) and
   [mobile reproduction](REPRODUCE-MOBILE.md). The candidate contains ChronoMLS
   and ChronoMedia device/simulator arm64 slices. See
   [the Swift module consumer](../tests/apple_module_smoke.swift) and
   [two-peer fixture](../tests/apple-device/Conversation.swift).
5. Android: follow [JNI/AAR input, ownership and cancellation contracts](ANDROID-BINDING.md).
   [NativeBridgeProbe.java](../tests/android/jp/co/chrono/protocol/NativeBridgeProbe.java)
   is a test consumer, not a complete Android application architecture.

## Application IO order

```mermaid
sequenceDiagram
 participant UI
 participant DB as Owner-scoped local DB
 participant Worker as Native worker
 participant Relay as Authenticated relay
 UI->>DB: Read history and subscribe
 DB->>Worker: Current state + expected revision + bound operation
 Worker-->>DB: Provisional next state and ciphertext
 DB->>DB: Atomically CAS state + outbox + history
 DB-->>UI: Publish committed local change
 DB->>Relay: Deliver committed outbox item
 Relay-->>DB: Receive authenticated envelope
 DB->>Worker: Validate/decrypt using current state
 Worker-->>DB: Provisional result
 DB->>DB: Atomically CAS state + dedup + history
 DB-->>UI: Publish after commit
 DB->>Relay: ACK after durable acceptance
```

A conflict means reload/re-evaluate; do not send a provisional ciphertext or
publish provisional plaintext after a failed commit. Do not remove signature,
owner, binding or durability checks to match a benchmark.

## ABI and key-handling checklist

| Boundary | Required usage |
| --- | --- |
| MLS C | Prefer `st_mls_evaluate_separate` with metadata excluding state; retain input buffers until the synchronous call returns |
| Result ownership | Copy/decode the response and state, then free the complete unchanged result once with `st_mls_free_separate`; never free its children separately |
| State parts | Returned states use the compact codec; earlier JSON states remain readable. Since 1.2.0 the OpenMLS values inside a state are stored in a binary form; 1.2.0 reads states written by earlier versions, but earlier versions cannot read a state written by 1.2.0 (their native API returns status 8), so never give a state back to an older library. To avoid reading and rewriting every conversation, convert once with `state_split` and keep the core, the KeyPackage inventory and each group as separate encrypted rows. Pass a container (`STMLSPT1`) with the core plus the parts an operation needs: the group for `group_*`, the inventory for `key_package`, joins and inventory reads, every group for `inspect_groups`, the selected group for legacy single-group operations. Write all returned parts and delete the returned group ids in one transaction; missing parts fail closed. A device may hold 2,048 two-member and roster groups together (256 before 1.39.0; earlier versions refuse a state with more). A whole state reaches its 32 MiB bound after several hundred groups, so hosts that expect more must store parts. `group_inspect` (1.39.0) reports the epoch and pending Commit of one two-member group from the core and that group's part alone; use it instead of `inspect_groups` when handling a message |
| Secret persistence | State contains secrets. Encrypt owner-scoped persistence; never log raw state, key, plaintext or authenticator |
| Media | Prefer the verified cancellable API; open requires a trusted expected digest and exact binding, not a digest taken from the untrusted file itself |
| Worker/callbacks | Native work is synchronous; do not call it on the UI thread. Callbacks must remain live, not throw/reenter native, and obey documented borrowed-buffer lifetimes |
| Restore | Keep staging invisible; publish only after full authentication/schema checks and atomic activation. Aborted operations must not replace active history |
| Key custody | Secret/private keys stay in device-controlled storage. The SDK does not automatically configure Keychain/Keystore or an account recovery service |

Exact byte bounds and statuses are in the checked-in
[MLS header](../core/e2ee-mls/ffi/include/safetap_mls.h) and
[media header](../core/e2ee-media/include/safetap_e2ee_media.h).
Use [C](../tests/c_abi_smoke.c) and [C++](../tests/cpp_abi_smoke.cpp) smoke consumers
for allocation/free examples. Fixed identities, keys and host file transport in
those test fixtures are not production enrollment or networking recipes.

Read [benchmarks](BENCHMARKS.md) for measured scope and [release gates](RELEASE-GATES.md)
before shipping. Existing successful results may be reused only for matching
inputs; a different library artifact needs its affected acceptance checks.

[Local platform packages and signature verification](PACKAGES.md).

## Native staging cleanup and opaque IDs

Updated 2026-10-30. Native file transforms can leave
`.st-e2ee-<32 lowercase hex>.partial` in the destination's private parent directory
after abnormal termination. Open/decrypt may leave plaintext there; the random
stage name is internal and is not returned to the host.

The host must coordinate cleanup at the **physical directory** level, across all
owners, processes, app extensions and workers that can use that directory:

1. Acquire a shared process-level lock or equivalent startup barrier respected by
   every producer; block new operations in that directory.
2. Confirm that every existing operation using the directory has finished. If
   zero live operations cannot be established, defer cleanup.
3. While keeping that exclusion, unlink only SDK orphan stages in that same
   destination private parent directory. Never overwrite, truncate or shred a
   stage: it may share an inode with an already published destination through a
   hard link. Check that the entry is a regular file without following symlinks,
   and use `unlinkat` relative to the held parent directory FD; never recursively
   delete. Never scan shared directories or treat filename matching alone as
   permission to delete.
4. Reconcile final destinations and database adoption using the host's operation
   journal, then release the barrier. Do not map individual random stage names to
   journal rows: the SDK does not expose that mapping.

Archive and roster IDs are opaque logical identifiers; they are not validated
filesystem paths and must never be directly concatenated into paths. Resolve
host-controlled private paths independently. This guidance applies to the native
C/Apple/JNI file APIs; Web Blob APIs provide no native file-cleanup API.
