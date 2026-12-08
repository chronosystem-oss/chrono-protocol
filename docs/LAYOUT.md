# Directory and publication strategy

<!-- doc-languages:start -->
**English** | [日本語](LAYOUT.ja.md) | [Français](LAYOUT.fr.md) | [Español](LAYOUT.es.md) | [العربية](LAYOUT.ar.md) | [简体中文](LAYOUT.zh-Hans.md) | [繁體中文](LAYOUT.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

Updated 2026-10-29. One repository holds the shared implementation and platform
packages; platform adapters do not duplicate cryptographic source.

```text
chrono-protocol/
  core/                   Shared Rust components, C ABI and upstream patches
    e2ee-mls/
    e2ee-media/
    e2ee-protocol/
    e2ee-ratchet-contract/
  packages/
    apple/                Swift actor and local Swift Package (SPM)
    android/              JNI/Java adapter, AAR and local Maven package
    web/                  Worker-only MLS/media and encrypted storage
  tests/                  Cross-language/platform consumers and dummy probes
  test-vectors/           Public dummy protocol vectors
  scripts/                Build, package, verification and export tools
  docs/                   Usage, architecture and benchmark guides
  provenance/             Source hashes and notice inventory
  notices/                Preserved upstream legal texts
  PUBLICATION.json        Exact public-source membership
  .cache/                 Ignored generated outputs; never published
```

| Boundary | Current state |
| --- | --- |
| `core/` | Existing Rust implementation, unchanged Cargo workspace relationships and ABI |
| `packages/apple/` | Local Package.swift, Swift actor and XCFramework preparation; remote distribution remains work |
| `packages/android/` | JNI/Java source, Gradle AAR and local Maven publication; remote release remains work |
| `packages/web/` | Worker-only MLS, STMEDIA1 media, encrypted IndexedDB and npm tarball; host admission/recovery and Web backup API remain work |
| `tests/` | Existing native/platform consumers; core-specific Cargo tests stay next to their crates |

`crates/` moved to `core/`, and `bindings/apple/` and `bindings/android/` moved to
`packages/`. Build scripts, current guide links, source hashes and the public
allowlist follow the new paths. Rust, Cargo manifests/locks, ABI headers, JNI/Java
and dummy-vector bytes are preserved. Historical measurement receipts retain
the paths and hashes of their original runs: they are not new-layout build proof.
Generated caches are not relocated or republished. A subsequent build may
recompile after the source path change. No old-path symlink is required.

## Private records and publication

The separate private sibling `chrono-protocol-internal` retains maintenance records,
the frozen pre-layout tree and original Git bundle. The current SDK Git history
also stays private. **Never push that existing history as the public repository.**

```sh
python3 scripts/export_public_source.py
```

This prepares a fresh `.cache/public-source/<uuid>` tree with exact allowlisted
files and an export hash manifest. It does not initialize Git, sign, upload or
publish. Eventual public Git history must start from the reviewed export with an
explicit company author/contact decision. `AGENTS.md` and other assistant instructions are local-only, ignored and untracked.
They must not be committed or selected for publication.

The exporter rejects escapes, symlinks, Git/cache/env paths, signing files and
selected secret patterns. This bounded check is not a comprehensive secret scan.
The only fixture exceptions are exact hash-pinned upstream Ed25519 documentation
and public DER test fixtures, never operational keys. Upstream notices remain.

XCFrameworks, AARs and Web outputs belong in ignored build output and
versioned release artifacts, not committed source. Signing/upload secrets belong
in external secret storage. Source publication and binary distribution still
require the [release gates](RELEASE-GATES.md).

[Directory verification record](../provenance/LAYOUT-VERIFICATION.json).

[Platform packages and signing](PACKAGES.md).

[Local learning examples](../examples/README.md)
are kept in `examples/{ios,android,web}`; generated projects, APKs and debug keys
stay ignored. These examples use ephemeral dummy sessions, not production storage.
