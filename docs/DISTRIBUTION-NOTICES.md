# Distribution notices and source availability

<!-- doc-languages:start -->
**English** | [日本語](DISTRIBUTION-NOTICES.ja.md) | [Français](DISTRIBUTION-NOTICES.fr.md) | [Español](DISTRIBUTION-NOTICES.es.md) | [العربية](DISTRIBUTION-NOTICES.ar.md) | [简体中文](DISTRIBUTION-NOTICES.zh-Hans.md) | [繁體中文](DISTRIBUTION-NOTICES.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

2026-10-29. Own code MIT and upstream terms remain distinct. Collection and
byte-verification are technical packaging checks, not legal approval.

## Before

```mermaid
flowchart LR
 C[Cargo notice inventory plus sodium] --> A[Apple sidecar]
 O[Own MIT plus references] --> B[Android AAR]
 R[Rust standard library / NDK runtime materials] --> G[Uncollected runtime notices]
 classDef old fill:#fee2e2,stroke:#b91c1c,color:#111827;
 class C,A,O,B,R,G old;
```

## After

```mermaid
flowchart LR
 C[Hash-verified Cargo and sodium texts] --> N[Distribution notice tree]
 R[Hash-verified runtime capsule] --> N
 N --> A[Apple sidecar and complete source offer]
 N --> B[AAR assets then consuming APK assets]
 B --> V[Exact names and bytes plus unchanged native/code evidence]
 classDef fixed fill:#dcfce7,stroke:#15803d,color:#111827;
 class C,R,N,A,B,V fixed;
```

Red is the prior incomplete boundary; green is the new assembly contract.
Inputs must have regular non-symlink paths, canonical relative names, exact
membership and matching SHA256. Reject missing/extra/changed files, incomplete
inventories or runtime capsule. Copy upstream text unchanged. APK notices come
from the consumed AAR, not a second source-tree copy. The entire Cargo inventory
is conservative and includes optional/build/dev packages; runtime materials
are a separate conservative graph. Neither is an exact binary SBOM or an
applicability opinion. No proprietary Apple/Android OS image enters the offer.

Existing native/Java behavior results may be reused only when extracted native
and bytecode inputs match. Verify the changed notice assembly and one real
consuming artifact. Do not rebuild Rust or rerun unrelated crypto suites solely
for added attribution files. Original incomplete candidates remain historical
acceptance fixtures, not newly approved distribution artifacts.

The matching complete source offer retains patched Cargo source and signed
libsodium source and verifies empty-Cargo-home offline resolution. Runtime
license texts do not imply all toolchain/compiler/std code was included in the
Cargo 199 vulnerability scan. Independent crypto and distribution reviews remain
separate gates. Publication still requires owner instructions and remote setup.


Source-offer preparation and public-source export both select files through
`PUBLICATION.json` and the same guarded input reader. They do not copy the private
Git history, internal records, caches or local-only assistant configuration. The
complete offer additionally resolves the locked third-party source/license graph;
this public-source subset alone is not a complete dependency source offer.
