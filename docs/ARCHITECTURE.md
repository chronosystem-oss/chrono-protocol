# Architecture and ownership

<!-- doc-languages:start -->
**English** | [日本語](ARCHITECTURE.ja.md) | [Français](ARCHITECTURE.fr.md) | [Español](ARCHITECTURE.es.md) | [العربية](ARCHITECTURE.ar.md) | [简体中文](ARCHITECTURE.zh-Hans.md) | [繁體中文](ARCHITECTURE.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

```mermaid
flowchart LR
 A[Application UI and owner-scoped DB] --> B[Swift / Java / Worker adapter]
 B --> C[Rust protocol / MLS / media]
 A --> D[Authenticated relay and transport]
 E[Platform key custody] --> B
 classDef app fill:#dbeafe,color:#111827
 classDef core fill:#dcfce7,color:#111827
 class A,B,D,E app
 class C core
```

Blue is caller-owned integration; green is the shared SDK core. The source is
split into independently locked Cargo workspaces, native C boundaries and platform
bindings. Rust crates are named `chrono-protocol-*`; the C headers
(`safetap_mls.h`, `safetap_e2ee_media.h`), the `st_mls_*` functions and the
`SAFETAP_*` build variables keep their earlier names for compatibility.

The caller must bind authenticated accounts/devices, atomically commit prepared
state/outbox/history with revision CAS, persist dedup and generation fences, enforce
relay authorization, and protect secrets in platform storage. C/JNI allocation
safety does not implement those obligations. See [usage](USAGE.md).

Local upstream patches and extracted-file hashes are retained in
[the source manifest](../provenance/SOURCE-MANIFEST.json); upstream license files
remain with the vendored source. Extraction history/internal reports are kept
outside the public SDK. Candidate dependency updates and packaging do not imply
that SafeTap has switched to this standalone artifact. See [layout](LAYOUT.md).
