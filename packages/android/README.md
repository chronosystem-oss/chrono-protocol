# chrono-protocol — Android

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.md)
<!-- doc-languages:end -->

Pre-release JNI/Java library: arm64-v8a, minSdk 26, Java 17 bytecode.
Other Android ABIs and a Kotlin coroutine wrapper are not provided yet.

`java/` and `native_bridge.c` call the shared implementation in `core/`.
`build.gradle.kts` builds the Java API, assembles a verified native AAR and writes
a local Maven repository. It uses Gradle's built-in Java/Maven plugins, not AGP;
the consuming Android application uses its normal Android Gradle Plugin.

```sh
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar=/absolute/path/to/verified-candidate.aar \
  -PchronoCandidateSHA256=EXPECTED_SHA256 \
  -PchronoUnsignedLocalCandidate=true
```

Build the native candidate first with `scripts/build_android_binding.py`.
The Gradle task requires the exact input digest, retains JNI libraries and legal
notices, rejects unsafe/duplicate ZIP paths and replaces classes.jar with the
current Java build. Generated AARs/Maven files stay in ignored `build/`.

Consumer coordinates in the local Maven repository:
`jp.co.chrono:chrono-protocol-android:1.0.0-rc.1`.
Use `implementation(...)` in the consuming Android application after adding the
local repository. No remote Maven Central upload is configured. The built-in Gradle signing plugin
can emit Central-compatible detached PGP signatures using external
`CHRONO_MAVEN_SIGNING_KEY` and `CHRONO_MAVEN_SIGNING_PASSWORD`. Signing is required
unless `chronoUnsignedLocalCandidate=true` is explicitly selected for a local test;
missing release keys fail closed. No release PGP key is included or generated.

Call `NativeBridge` from an application worker thread, never the UI thread.
`evaluateSeparate` returns metadata and a private state sidecar; an empty sidecar
means no replacement. Atomically persist owner-bound state/outbox/history and
revision before send/ACK/UI publication. Secure key storage, encrypted local DB,
account/generation fences and replay-safe synchronization remain app responsibilities.
JNI temporary copies are wiped; JVM copies/GC are not guaranteed erased.

Verify the signed exact package manifest with an independently pinned public key
before consuming the AAR. AAR libraries are not APK-signed; the consuming APK is
signed separately by its application owner. Current APK test signing uses a
separate disposable debug key and is not a production signature.
