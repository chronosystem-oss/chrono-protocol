# SafeTap immutable memory-storage value candidate

Created by Kimiharu Miyakoshi on 2026/10/25.
Copyright © 2003-2026 Chronosystem Co., Ltd.

SPDX-License-Identifier: MIT
The upstream crate and this patch remain MIT licensed; see `LICENSE`.

Origin: `openmls_memory_storage`0.6.0, crates.io checksum `ce927945a16eaa19302ed5ccef052f01ba68f2ba7ae67e4ac4ff2fc661445364`, upstream commit `3a3e35de3feeca8f6605143c464d5452ae584d43`, path `memory_storage`. Original registry sources, generated/original Cargo manifests, README, changelog and tests are retained. MIT license text is retained from the OpenMLS project license, also present in the adjacent existing OpenMLS Basic Credential vendor.

Public storage keys remain owned `Vec<u8>`. Values become `SharedValue`, an immutable `Arc`-owned byte vector with a checked cached length for its exact compact legacy JSON byte array. `Clone` shares the bytes; `From<Vec<u8>>` takes ownership and computes the cache. Read access is `AsRef<[u8]>`/`Deref<Target=[u8]>`; there is no mutable byte access or `Arc::make_mut`. Eq/Hash depend only on bytes; Debug reports length without contents. Serialization/deserialization remains the old `Vec<u8>` sequence, excluding the cache and Arc identity.

Storage writes always replace values. List append/remove deserialize the old shared bytes and publish a newly serialized value only after success. All direct insert paths, including optional virtual-client state and persistence/test-utils loaders, convert through `SharedValue::from`. Existing delete/locking/version/StorageProvider operations are retained. No crypto algorithm, storage key format or wire format is changed.

`SharedValue::json_array_len() -> Option<usize>` is the exact compact `serde_json` byte-array length; checked arithmetic overflow returns None for the SDK's size gate to reject. Empty is 2; nonempty is 1+byte_count+sum(decimal_digits(byte)). Serialization is still performed by serde for the real persistence boundary. Secret byte values are shared until every owning snapshot/overlay drops. The initial value-only stage did not eliminate map/key cloning; the persistent successor below addresses that remaining copy. Neither stage claims zeroization.

Root integration owns Snapshot KV's type/import/export and size gates. This directory alone does not prove SDK snapshot failure isolation or product persistence performance; the root suite/native benchmark must exercise those after integration. Test/check results are recorded below after execution.

The upstream MIT text was checked on 2026-10-25 against the [official commit license](https://raw.githubusercontent.com/openmls/openmls/3a3e35de3feeca8f6605143c464d5452ae584d43/LICENSE).

Before:

```mermaid
flowchart LR
 A[Base map: owned keys + value bytes] -->|clone full bytes| B[Overlay map: owned keys + copied bytes]
 classDef map fill:#ddf;
 class A,B map;
```

After:

```mermaid
flowchart LR
 A[Base map: owned keys] --> C[Immutable SharedValue Arc: bytes + exact JSON length]
 B[Overlay map: copied keys] -->|unchanged| C
 B -->|write replacement| D[New immutable SharedValue]
 classDef map fill:#ddf;
 classDef shared fill:#dfd;
 class A,B map;
 class C,D shared;
```

Blue=map/key ownership, green=immutable value allocation. The maps and keys still clone; the value bytes do not. Publishing an overlay replaces its own map entry without modifying the allocation referenced by the base.

## Vendor acceptance

`cargo test -p openmls_memory_storage --all-features`: **11/11 passed** (8 local tests plus 3 existing upstream proposals/virtual-client cases). Local tests cover exact JSON cached size/byte-array serialization, legacy Snapshot KV JSON, Arc pointer sharing/immutable overlay writes, append/remove/delete and failed malformed append isolation, byte-identical old binary format, and old base64 persistence. Send+Sync and secret-redacted Debug are checked.

`cargo clippy -p openmls_memory_storage --all-features --all-targets -- -D warnings`: success. Source was formatted with Rust 1.91 rustfmt. Test/clippy output and public-source hashes are kept in the maintainers' private verification records (not published); target output is excluded from Git. This package-level result does not replace root SDK failure/CAS/size-cap/interop acceptance or native performance measurements. No main SDK source/Cargo/benchmark file was edited by this patch's owner.

## Default workspace-test integration correction

The original all-features package acceptance did **not** prove a default-feature workspace test. Once this vendor became a workspace member, its upstream `cfg(test)` V_TEST implementation compiled without the trait crate's `test-utils` feature and the initial root run failed with 198 unresolved-type/trait errors. That failed log is retained in the maintainers' private verification records (not published); it is not replaced by a success claim.

The correction adds `openmls_traits = { version = "=0.6.0", features = ["test-utils"] }` under **dev-dependencies only** in this vendor Cargo.toml. Normal dependencies and product default features are unchanged; tests are not gated away. `cargo test -p openmls_memory_storage --no-default-features` now passes 7 tests (6 local plus 1 upstream proposals). `cargo check` with the same default-feature selection passes. The `cargo tree -e features,no-dev` capture contains no `test-utils` feature, confirming that the new activation is confined to test/dev resolution. The full default workspace test remains the root integrator's separate acceptance after source freeze.


## Persistent ordered-map successor (SDK19 candidate)

`MemoryStorage.values` now holds `RwLock<SharedMap>`. SharedMap's private inner store is `rpds::RedBlackTreeMapSync<Vec<u8>,SharedValue>`; unchanged nodes/entries/keys/values are structurally shared through thread-safe Arc pointers. Exact `rpds = "=1.2.1"` is pinned; its official version Cargo/license is MIT. The crate archive checksum is `e025feb26210bc196b908e72deb063b1b4000754304341cbc168a1e72c857ebc`. Registry archives were hash-checked against Cargo.lock for rpds, archery 1.2.3, smallvec 1.16.4 and triomphe 0.1.17; full MIT/Apache license copies and exact dependency metadata are retained in the maintainers' private verification records (not published).

Before persistent-map integration:

```mermaid
flowchart LR
 A[Snapshot sorted KV Vec] -->|clone every key / rebuild map| B[Provider HashMap]
 B -->|walk + collect + sort| C[Next sorted KV Vec]
 classDef map fill:#ddf;
 class A,B,C map;
```

After:

```mermaid
flowchart LR
 A[Snapshot SharedMap root + exact total size] -->|O1 clone| B[Provider SharedMap root]
 B -->|write OlogN copied nodes| D[Changed path / new immutable entry]
 B -->|O1 memtake export| C[Next Snapshot SharedMap]
 A --> E[Unchanged Arc nodes / key Vec buffers / values]
 C --> E
 classDef map fill:#ddf;
 classDef share fill:#dfd;
 class A,B,C map;
 class D,E share;
```

Blue=map-root ownership, green=structural sharing or changed entries. Clone/export are logically constant-time; last-owner destruction/clear or actual JSON persistence still traverse data. Successful writes pay tree-path updates and only the changed key's JSON length computation, not an entire-provider scan. `retain` necessarily scans and removes selected keys, and real serialization remains O(total bytes).

The wrapper exposes read-only get/iter/keys/values/indexing plus controlled insert/remove/clear/retain. No entry/get_mut/DerefMut bypass is exposed. The checked exact outer legacy JSON length is updated from old/new pair contributions; overflow is None for the root size gate to reject. A retain successor is published once, preserving the receiver even if its read-only predicate panics.

Serialization remains `[[key-array,value-array],...]` in ascending byte-key order. Canonical old writer output is byte-identical. Nonstandard unsorted old input is accepted and canonicalized, **not preserved byte for byte**. Deserialization and the fallible `try_from_iter` reject duplicate keys, including equal-valued duplicates. No infallible FromIterator is provided. Optional binary deserialization also rejects duplicate storage keys. Existing binary/base64 formats and StorageProvider methods remain supported.

Package acceptance: **17/17 all-features tests**, **13/13 default-feature tests**, and all-features/all-targets clippy `-D warnings` succeed. This retains the previous 11 regressions and adds 6 map tests for ordered legacy JSON/duplicate rejection, checked cache deltas/overflow, cheap clone/key-buffer sharing and immutable writes, retain/panic rollback, and fallible construction. Full SDK/default-workspace/benchmark acceptance is separately owned by the root integration; these package results do not assert libsignal performance parity.

## Binary single-entity values (2026-12-12)

Single stored entity values (tree, group context, interim transcript hash, confirmation tag, signature key pair, key package, PSK, encryption key pair, group state, message secrets, resumption PSK store, own leaf index, epoch secrets, epoch key pairs, join config, queued proposal and the feature-gated application export tree / virtual-client values) are written by `value_codec::encode`: the two bytes `0xB5 0x01` followed by one value of a compact self-describing serde format (type tag + payload; LEB128 integers, length-prefixed bytes and strings, counted seqs and maps, and a packed form for sequences of `u8`). It follows serde_json's data model (structs as field-name maps, externally tagged enums, `None` as unit) and supports `deserialize_any`, which `tls_codec::VLBytes` and OpenMLS's `#[serde(untagged)]` join-config format require. Reads go through `value_codec::decode`: a value starting with the two marker bytes is decoded as binary (all input consumed, nesting at most 128, counts and lengths bounded by the remaining input, invalid UTF-8 and unknown tags rejected; field and variant names only as strings and the negative-integer tag only for negative values, so a value has one encoding apart from the byte forms below); any other value is decoded with serde_json as before, so states written by earlier versions remain readable and are rewritten value by value as OpenMLS writes them. Earlier versions cannot read a binary value: their storage reads `unwrap` the serde_json result, so the read panics (their C ABI catches it and returns the panic status 8; the earlier WebAssembly adapter has no unwind boundary). A state written by this version must not be given to an earlier one.

Unchanged: storage keys (still serde_json), list values (`append`/`remove_item`/`read_list`, which compare element bytes), own raw records, the persistence/binary map formats, StorageProvider methods, cryptography and wire formats. Direct single-value reads that previously panicked on a malformed value (`unwrap`) now return `SerializationError`.

Writing uses one pass into a buffer that grows by copying into a larger allocation and wiping the old one, and returns an allocation of the exact length, so no freed allocation keeps a copy of secret bytes. `decode_entity_value` exposes the same read for diagnostics and tests. Error values carry no decoded bytes. Byte strings are read from the bytes, packed-u8 or general seq form, because `tls_codec::VLBytes` accepts each. A 1-byte element can describe a large default value, so decoded memory can exceed the input by more than with JSON; the input stays bounded by the snapshot size limit. `u128`/`i128` are not supported (no stored OpenMLS type uses them).

Measured on the root benchmark (1:1 send and receive through `st_mls_evaluate_separate`, release, same machine, alternating with the previous build): 0.357 ms → 0.182 ms per message pair, state 34.8 KB → 12.9 KB. A state written by the previous version keeps its unchanged JSON values until OpenMLS rewrites them (0.32 ms per pair until then).

## File and message I/O update (1.3.0)

Storage key assembly borrows the serialized bytes and allocates the full key once.
The JSON budget counts decimal digits in bounded 16 KiB blocks using u16 partial
sums. Shared values and binary encoder scratch buffers use zeroize on the aligned
u128 middle and both byte edges. Unused capacity is still erased before release.
Storage key bytes, entity encodings and the logical size limit are unchanged.
