# Android JNI candidate

<!-- doc-languages:start -->
**English** | [日本語](ANDROID-BINDING.ja.md) | [Français](ANDROID-BINDING.fr.md) | [Español](ANDROID-BINDING.es.md) | [العربية](ANDROID-BINDING.ar.md) | [简体中文](ANDROID-BINDING.zh-Hans.md) | [繁體中文](ANDROID-BINDING.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

2026-10-29. Private arm64 AAR, API 26 build floor, Java 17 bytecode (D8).
This is a bounded native adapter, not an Android chat application or a claim
that every supported Android version has been executed.

## Before

```mermaid
flowchart LR
    A[Native executable tests] --> B[Shell-owned private paths]
    B --> C[App sandbox unverified]
    classDef known fill:#d7f0de,color:#102a15
    classDef gap fill:#ffe1d5,color:#512512
    class A,B known
    class C gap
```

## After

```mermaid
flowchart LR
    A[Hash-pinned two native libraries] --> B[Private AAR]
    B --> C[Fresh test-only APK consumes AAR]
    C --> D[Actual ART / JNI / app-private storage]
    D --> E[Result and exact-owned cleanup receipt]
    classDef measured fill:#d7f0de,color:#102a15
    class A,B,C,D,E measured
```

Green indicates the verification path; the dated evidence report supplies each
actual result, including failures. Diagrams alone are not acceptance.

| Boundary | Contract |
| --- | --- |
| MLS separate state | Metadata 128MiB, state 32MiB (the Rust FFI request/state bounds); exact parent free; independent Java copies |
| Archive key | Input/output 32 bytes |
| File stream | Key 32, binding 65, digest 32; bounded absolute UTF8 path; verified stream |
| Cancellation | AtomicBoolean polled synchronously; null flag means no cancellation |
| History06 |256KiB codec input bound, nonnegative limits |
| Storage | Caller owns authorization, private directory, key custody, CAS/persistence |
| ABI | Public native signatures/classes retained in consumer Proguard rules |
| Secrets | JNI temporary copies wiped; JVM/GC copies are not guaranteed erased |

The app sandbox exposed an OS-owned `/data/user/<current-user>` alias that a
shell test cannot reveal. Only this fixed ancestor may be resolved, and only to
itself or `/data/data`; untrusted suffixes still use FD-anchored no-follow IO.
This is not secondary-user/work-profile certification. FIFO inputs use a
nonblocking open followed by regular-file validation; they cannot wait for a writer.

Build with `scripts/build_android_binding.py RELEASE_DIRECTORY --input-manifest FILE`.
The manifest requires schemaVersion 1, kind `android-native-candidate`, abi
`arm64-v8a`, and exactly both .so basenames under `libraries` with SHA256 values.
A candidate manifest freezes inputs; it does not assert prior admission.
Input, private copy, AAR, extracted consumer and APK copies are compared.
All native ELF LOAD segments require 16KiB alignment.

Run `scripts/test_android_binding.py RECEIPT --emulator emulator-PORT` only on the
named dedicated Chrono AVD. Physical serials and pre-existing packages are refused.
Each fresh APK has no network permission, is test-only/debug-only, and contains
public dummy data. Success removes only its newly owned verified package.
Failure preserves exact package/hash/phase/ownership in a receipt and requires
reverification before explicit cleanup. Never delete by namespace prefix.

The test-only native raw-path diagnostic can return 4020 (ENOTDIR at the OS alias).
That is an observation, not a success predicate: authenticated real SDK file
operations, rejection cases and cleanup must pass. It is not shipped in the AAR.

[Local platform packages and signature verification](PACKAGES.md).

## Native stages and logical IDs

Native file transforms may leave plaintext `.st-e2ee-<32 lowercase hex>.partial`
stages after a crash. Cleanup requires a barrier over the whole physical private
directory: block new work and establish zero live operations across every process
and worker before removing orphans. Stage names are internal and cannot be
matched individually to host journal rows. Unlink stages only; never overwrite,
truncate or shred them because a hard link may share their inode with a published
destination. Check regular-file type without following symlinks, use `unlinkat`
relative to the held parent directory FD, and never recursively delete.
Archive/roster IDs are opaque and
must not be concatenated into filesystem paths. Follow the
[native cleanup procedure](USAGE.md#native-staging-cleanup-and-opaque-ids).
