# Apple, Android and Web packages

<!-- doc-languages:start -->
**English** | [日本語](PACKAGES.ja.md) | [Français](PACKAGES.fr.md) | [Español](PACKAGES.es.md) | [العربية](PACKAGES.ar.md) | [简体中文](PACKAGES.zh-Hans.md) | [繁體中文](PACKAGES.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

2026-10-29. Local pre-release packages exist; no registry or public release upload
has occurred. These libraries do not replace the application's storage, identity
admission, account fences or transport authorization.

| Platform | Source | Local deliverable | Verified scope | Remaining scope |
| --- | --- | --- | --- | --- |
| Apple | `packages/apple` | Swift Package + two XCFrameworks + Swift actor | Four focused tests, including pinned bidirectional messaging/tamper rejection, on arm64 iOS Simulator | Minimum iOS 17 runtime, remote binary URLs/release signing identity, full high-level media wrappers |
| Android | `packages/android` | AAR + POM in local Maven repository | Rust 1.99.1 rebuild, Gradle Maven AAR consumed by a fresh dummy APK on a dedicated arm64 emulator; notice/native hashes checked | Physical-device run, other ABIs, ergonomic Kotlin layer; real PGP release signature |
| Web | `packages/web`, `core/e2ee-mls/web-adapter` | ESM/types + WASM + npm tarball | Node/Chromium Worker MLS and STMEDIA1 attachments, native interoperability; encrypted DB/CAS/revocation/failure rollback with networking disabled | Web backup/archive API, Safari/Firefox, npm publication/provenance; host unlock/recovery and full-DB rollback anchor |

The 2026-10-29 continuation rebuilt all three native targets with Rust 1.99.1.
A new SPM package and Maven AAR were exercised on dedicated virtual devices;
iOS/Android message and media probes exchanged fixtures in both directions.
Earlier minimum-OS runs remain historical; this is not new iOS 17/API 26 runtime
certification or a physical-device run. Web attachment bytes use the native
STMEDIA1 format via pinned/bundled libsodium 1.0.22. Web storage uses authenticated
AES-256-GCM and real IndexedDB transactions; see its README for the threat model.
No native protocol/signature or atomic-persistence checks were weakened.

## Build and consume

The source/package version is `1.38.1` across owned Rust crates,
Android/Maven, npm and Apple package preparation. SwiftPM release preparation
uses the source Git tag `v1.38.1`; GitHub releases carry the source
only, and no registry package has been published.
Existing generated artifacts and historical receipts retain their original versions.


Read the platform READMEs for current APIs and limits:
[Apple](../packages/apple/README.md), [Android](../packages/android/README.md),
[Web](../packages/web/README.md). Use the currently pinned Rust 1.100.1 (original package acceptance used 1.91.0; the recorded native rebuild used 1.99.1), wasm-bindgen CLI 0.2.130,
full Xcode for Apple and Gradle 9.2.1/JDK 21 for the tested Android setup.
Node 24.13.0 and Playwright 1.64.1 were used for Web fixture tests.

```sh
# Collect complete legal materials, after the native sodium setup in existing guides.
python3 scripts/collect_notices.py --fetch-missing
# Keep NOTICE_INVENTORY as the inventory.json path printed above.

# Apple: native candidate assembly remains in package_apple_candidate.py.
python3 scripts/prepare_apple_package.py "$APPLE_CANDIDATE" \
  --unsigned-test-input --codesign-identity -
# Use the generated package path with SwiftPM/Xcode, not the source directory
# whose ignored Artifacts/ inputs have not been prepared.

# Android: native input is the exact candidate AAR from build_android_binding.py.
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar="$ANDROID_CANDIDATE_AAR" \
  -PchronoCandidateSHA256="$ANDROID_CANDIDATE_SHA256" \
  -PchronoUnsignedLocalCandidate=true

# Web: wasm32 target + exact wasm-bindgen CLI must be installed first.
python3 scripts/build_web_package.py --notices "$NOTICE_INVENTORY"
```

These local-test switches are deliberate and must not be treated as release
signing. Native input hashes and notice inventories must come from accepted
candidate preparation. A hash that an attacker supplies together with a download
is not independent publisher authentication.

## Distribution signatures and trust

| Layer | Implementation | Test/result |
| --- | --- | --- |
| Exact payload manifest | `scripts/sign_package.py`, minisign detached signature over version + exact file hashes | Apple/SPM tree, Android/Maven tree and Web tarball signed and verified with a disposable key; additions rejected |
| Package signature negatives | `scripts/tests/test_package_signatures.py` | Changed/missing/extra payload, wrong key, changed manifest, symlink, bundled key, version mismatch and overwrite rejected |
| Apple code signature | `prepare_apple_package.py --codesign-identity` | Ad-hoc XCFramework signature/strict verification only; no real company key used |
| Maven PGP | Built-in Gradle `signing` plugin, external in-memory PGP key | No-key release signing fails; explicit unsigned local candidate succeeds; real PGP key not tested |
| Web registry provenance | Separate npm/OIDC release setup | Not configured or claimed |

Release procedure:

1. Select and protect the actual signing identity/key outside this repository.
2. Pin the publisher's public verification key through a separately trusted channel.
3. Finish packaging before signing. Keep raw logs, caches and keys outside payloads.
4. Sign, then verify both the expected version and the exact distribution files:

```sh
# Secret key file comes from external local/CI secret storage. Never commit it.
CHRONO_SIGNING_KEY_FILE="$EXTERNAL_SECRET_KEY" \
  python3 scripts/sign_package.py sign "$PAYLOAD_DIRECTORY" --version 1.38.1
python3 scripts/sign_package.py verify "$PAYLOAD_DIRECTORY" --version 1.38.1 \
  --public-key "$PINNED_PUBLIC_KEY"
```

The trusted public key must be outside the artifact directory. Verification
rejects modified, extra or missing files; the expected version prevents accepting
a different version at that call site. Minisign does not automatically enforce
key rotation/revocation or integrate itself into SwiftPM/Gradle/npm installation.
The owner must pin the key/version and run verification in the consuming/release
workflow. Never use a test key/ad-hoc signature as a release identity.

For real Apple identity signing, supply the explicit Keychain identity rather
than `-`; no identity is auto-selected. For Maven PGP use externally supplied
`CHRONO_MAVEN_SIGNING_KEY`/`CHRONO_MAVEN_SIGNING_PASSWORD` and omit the unsigned
local switch. AARs are not APK-signed; APK signing belongs to the consuming app.
Npm tarball integrity/provenance, Apple code signing and Maven PGP are distinct
from the cross-platform detached signature; none implies a security audit.

## Reproduction and evidence

```sh
python3 -m unittest discover -s scripts/tests -p test_package_signatures.py -v
# Real local payloads, disposable signing key only:
python3 scripts/test_signed_packages.py --apple "$GENERATED_SPM_PACKAGE" \
  --android "$LOCAL_MAVEN_REPOSITORY" --web "$NPM_TARBALL"
```

Web's source-package test commands are in its README. Source and generated-package
WASM files must match the accepted build; generate glue before running tests.
Rebuild only affected parts. Original Swift/Gradle integration failures were
corrected (signed integer bridge and Gradle `java` DSL name collision). No private
logs or key bytes are included in the [validation record](../provenance/PACKAGE-VALIDATION-20261029.json).

The updated lockfile was checked against the existing local advisory corpus
(1,381 entries, freshness not established): zero vulnerability matches and one
existing unmaintained-package warning, `proc-macro-error2`2.0.1 /
RUSTSEC-2026-0173. This is not a fresh comprehensive security audit.

## Primary references checked 2026-10-29

- [Apple binary Swift packages](https://developer.apple.com/documentation/xcode/distributing-binary-frameworks-as-swift-packages): local binary targets are packaged XCFrameworks; a checksum is not a publisher signature.
- [Android library publication](https://developer.android.com/build/publish-library/upload-library): publish libraries through a Maven repository for consumers.
- [Gradle signing plugin](https://docs.gradle.org/current/userguide/signing_plugin.html): publication signatures and external/in-memory PGP keys.
- [npm provenance](https://docs.npmjs.com/generating-provenance-statements/): registry/OIDC provenance is distinct from local artifact signatures.
- [Rust wasm target](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html), [getrandom](https://docs.rs/getrandom/latest/getrandom/): native filesystem/OS APIs do not become browser APIs; JS-backed randomness needs explicit support.

See [release gates](RELEASE-GATES.md) before making any public or stable release.

## Rust compiler update — 2026-10-29

The initial acceptance compiler 1.91.0 was retained for reproducibility, not because
it was the latest release. Development/build pins and the immutable Linux CI image
now select 1.99.1. The Web builder reads the root pin instead of overriding it with
a hard-coded older compiler. Component `rust-version` declarations remain the
separate minimum supported Rust version 1.91. No native cryptographic source or
upstream dependency versions changed. Historical benchmarks and package receipts
keep their original compiler/inputs; the original Apple/Android acceptance receipts were not relabeled. A separate
subsequent rebuild and runtime check is recorded in the continuation below.

Rust 1.99.1 runtime attribution is retained alongside 1.91 material for older
candidates. See the [upgrade verification record](../provenance/TOOLCHAIN-1.99.1-VALIDATION-20261029.json).
The [official announcement](https://blog.rust-lang.org/2026/10/15/Rust-1.99.1/)
is dated October 15; the [GitHub release](https://github.com/rust-lang/rust/releases/tag/1.99.1)
shows October 16. Verification here is scoped to the recorded local checks; it
is not a new physical-device, hosted-CI or performance certification.

## Rust compiler update — 2026-12-12

Development/build pins, component toolchain files and the immutable Linux CI image
now select Rust 1.100.1 (`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, the commit of the
[GitHub release](https://github.com/rust-lang/rust/releases/tag/1.100.1) tag). The
minimum supported Rust version stays 1.91. No cryptographic source or dependency
version changed. Rust 1.100.1 runtime attribution is added; the 1.99.1 and 1.91
material stays for earlier candidates. Host tests and the Linux CI image were run with
1.100.1. The iOS, Android and Web native artifacts were not rebuilt with 1.100.1;
their recorded runs remain the 1.99.1 continuation below.

## Continuation: packages, Web storage and publication preparation

See [accepted continuation evidence](../provenance/SDK-CONTINUATION-20261029.json)
and [release setup draft](../release/SETUP.md). Distribution names were approved:
`chronosystem-oss/chrono-protocol` / `@chronosystem-oss/chrono-protocol`. Ownership, remote
security/trusted-publishing settings and production signing keys are not verified.
A manual source workflow, Web acceptance workflow and review-bundle generator are
prepared; no hosted workflow execution or external resource creation is claimed.
The review packet contains deterministic XCFramework ZIPs, real SwiftPM checksums,
a root-manifest draft, local Maven artifacts and the npm tarball. Re-sign and
regenerate final checksums before public release; do not publish test identities.

The rebuild exposed and fixed iOS linker sysroot selection (host CLT SDK vs target
SDK). Native fixture examples also gained distinct output names to prevent Cargo
cross-crate `mobile_interop` collisions; original CLI aliases remain available.
The media-native harness canonicalizes only its newly owned temporary directory,
not arbitrary application paths. Browser test ordering was corrected to allow a
transaction that finishes before revocation, while proving no old-generation data
survives or can be committed afterward. These original failures are retained in
private logs and summarized in the acceptance record.

## Final package-boundary corrections — 2026-10-29

Source assembly now selects exact public membership rather than copying local
source directories wholesale. Signed input receipts remain bound to the verified
manifest, and sign/verify authenticate private snapshots of the intended bytes.
Review bundles also reject private/assistant/symlink entries and input changes.
Generated Apple/Web packages carry all seven README locales. Sibling language
links remain local; cross-guide links target the source tag of the same version
and work once that tag is pushed. See
[scoped review](VALIDATION.md#final-scoped-review-and-corrections--2026-10-29).
