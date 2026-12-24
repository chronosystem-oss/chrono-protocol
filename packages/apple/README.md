# ChronoProtocol — Apple / Swift Package

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.md)
<!-- doc-languages:end -->

Version: `1.38.1`. The release preparation uses the source Git tag
`v1.38.1` for SwiftPM; `Package.swift` has no package-version field. GitHub
releases carry the source only, and no registry package has been published.

Pre-release local SPM package for arm64 iOS 17+ and arm64 iOS Simulator.
No macOS, x86 simulator or public URL-based package release is claimed.

`Sources/ChronoProtocol` wraps the common MLS C ABI in a serialized Swift actor.
It also exposes the media archive-key derivation. File/archive transforms remain
available through the native `ChronoMedia` module; high-level Swift wrappers for
all native operations are not yet provided.

Prepare a **generated local package** with verified XCFrameworks using the
repository's `scripts/prepare_apple_package.py`. Its output contains this
Package.swift, sources, tests, artifacts and distribution notices. The source
checkout alone does not contain the ignored `Artifacts/` binaries.

```swift
import ChronoProtocol
let engine = ChronoProtocol()
let output = try await engine.evaluate(metadata: requestJSON, state: currentState)
```

Requests use the existing bound MLS ABI JSON contract. Returned metadata and
state are private. Empty returned state means no replacement, not a request to
erase existing state. A successful operation is provisional: atomically commit
owner/generation, expected revision, next state, outbox and history before network
send or UI publication. Never persist state as plaintext or log request/results.
Swift/GC-managed caller copies are not guaranteed erased.

The package uses an actor rather than the main UI actor. Secure Keychain storage,
account/device enrollment, OS file protection and backup policy remain host
responsibilities. No automatic Keychain writes or network calls are performed.

Release preparation accepts an explicitly configured Apple signing identity and
never auto-selects a developer/company identity. Ad-hoc signatures are local tests
only. Verify the exact distribution manifest with a separately pinned public key;
a SwiftPM checksum alone does not establish publisher identity.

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
[native cleanup procedure](../../docs/USAGE.md#native-staging-cleanup-and-opaque-ids).
