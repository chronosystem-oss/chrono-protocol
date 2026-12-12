# Development

<!-- doc-languages:start -->
**English** | [日本語](CONTRIBUTING.ja.md) | [Français](CONTRIBUTING.fr.md) | [Español](CONTRIBUTING.es.md) | [العربية](CONTRIBUTING.ar.md) | [简体中文](CONTRIBUTING.zh-Hans.md) | [繁體中文](CONTRIBUTING.zh-Hant.md)

[Documentation](docs/README.md)
<!-- doc-languages:end -->

Chronosystem-authored code uses MIT. Contributions must preserve applicable
upstream licenses and attribution; do not present third-party code as newly
MIT-licensed. Public contribution/maintainer setup awaits the remote repository.

Preserve wire bytes, signature validation, authenticated framing, ownership and
generation fences, atomic persistence and fail-closed behavior. Do not omit
verification or durability to improve benchmark numbers. Keep the pre-release
status and unresolved release gates visible.

Use existing successful verification results when relevant source, dependencies,
tools and execution conditions match. Rerun only the affected tests for a stated
change/failure/missing proof. Keep original failures and timestamps. Separate
functional correctness, memory, speed, platform execution and audit claims.

Use only public dummy fixtures. Do not add credentials, simulator/device data,
production logs, built targets or private-repository URLs. Record changes to
upstream code independently from integration changes. Changes require review
and CI; do not publish packages or enable production flags from a test script.

## Rust toolchain and minimum supported version

The exact build compiler is pinned in root `rust-toolchain.toml` (currently 1.100.1).
Owned component toolchain files, the immutable CI image and build helpers must
follow that pin. `Cargo.toml`'s `rust-version` is the minimum supported Rust version
(MSRV), currently 1.91; do not raise it just to select a newer development compiler.

For compiler upgrades, run affected native/foreign-ABI/Web checks and target
compilation, retain original measurement conditions, and collect matching Rust
runtime/license notices before making new distribution artifacts. Old package
receipts remain evidence for their recorded compiler; they are not upgraded by
editing a TOML file. `test_toolchain_policy.py` guards configuration/notice drift.
