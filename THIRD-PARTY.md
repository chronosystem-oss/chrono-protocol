# Third-party source and distribution scope

<!-- doc-languages:start -->
**English** | [日本語](THIRD-PARTY.ja.md) | [Français](THIRD-PARTY.fr.md) | [Español](THIRD-PARTY.es.md) | [العربية](THIRD-PARTY.ar.md) | [简体中文](THIRD-PARTY.zh-Hans.md) | [繁體中文](THIRD-PARTY.zh-Hant.md)

[Documentation](docs/README.md)
<!-- doc-languages:end -->

The vendored directories in `core/e2ee-mls/vendor` retain their upstream
LICENSE, copyright and package metadata. They include patched OpenMLS provider,
credential and storage components, ed25519-dalek and curve25519-dalek. Their
upstream version strings alone do not identify our modified source; use the
extraction manifest's file hashes and retain patch provenance.

Cargo.lock files record registry package versions/checksums. libsodium is built
separately from signed 1.0.22 source under its ISC license. Its source/license
must accompany the appropriate binary distribution notices; the build receipt
is not a complete legal review or SBOM.

Before public release, produce a complete dependency inventory and notices for
the exact published feature/target/artifact graph, including Cargo-external
libraries. Reconcile upstream origins and patch diffs, preserve the selected own-code MIT license, and review source and binary distribution separately. No license
compatibility approval is implied by copying files or passing tests.

Research-only libsignal comparisons and experimental pairwise implementations
are intentionally outside this initial repository's scope.

The conservative [notice inventory](provenance/notice-inventory.json)
is the historical pre-Web inventory: 199 resolved package entries and hashes/origins for collected legal
files, including exact-commit upstream supplements. Actual text is retained in
the private candidate packet. Collection is not applicability approval: the
hpke-rs family MPL declarations versus repository-root legal files remain a
specific review item. No root license replaces a package declaration.

Own-code MIT was selected by the owner on 2026-10-29. This does not relicense
vendored dependencies. The private complete source offer includes frozen Cargo
sources, local upstream patches, signed libsodium source and the unmodified
official MPL 2.0 text. Cargo dependency manifests must resolve inside that offer
with an empty Cargo home and offline mode. This tests source completeness;
it is not legal approval or an independent security audit.


The [runtime capsule](notices/runtime/manifest.json) separately preserves Rust
standard-library/compiler-builtins and conservative Android NDK toolchain/sysroot
notice materials. These are outside the Cargo 199 graph. Real static archives and
ELF symbol/dependency evidence identify runtime linkage; preserved toolchain-wide
text is a conservative superset, not an exact linked-component license opinion.
Compiler-builtins' upstream expression is retained without simplifying it to MIT.
The unmodified official [MPL 2.0 text](notices/MPL-2.0.txt) accompanies all candidate
notice trees, irrespective of conflicting upstream root legal-file declarations.

The common distribution helper verifies exact membership and original hashes,
then supplies Cargo/sodium/runtime/MPL texts to Apple sidecars, Android AAR assets
and the AAR-consuming APK, and the complete source offer. Adding notice text does
not establish legal approval, a complete binary SBOM or inclusion of std/compiler
code in the Cargo vulnerability scan. See [assembly contract](docs/DISTRIBUTION-NOTICES.md)
and [validation scope](docs/VALIDATION.md).

The 2026-10-29 Web package pass collected an updated 201-package conservative
resolution with no missing notice files. Its complete inventory/legal texts are
included in generated package notices; the historical source inventory above
is retained for provenance. See [platform packages](docs/PACKAGES.md).

Web runtime dependencies `libsodium-wrappers-sumo` and `libsodium-sumo`0.8.4 are
pinned and bundled in the npm payload, with unmodified ISC license texts under
`notices/javascript`. The resolved npm integrity hashes are recorded in the
lockfile; `npm ci --ignore-scripts` is used for assembly. Runtime sodium must
report 1.0.22. These JavaScript dependencies are outside the Cargo inventory.
Playwright and TypeScript are development-only and not bundled as application
runtime dependencies. Their own licenses remain in force.
