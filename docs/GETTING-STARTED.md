# First encrypted conversation

<!-- doc-languages:start -->
**English** | [日本語](GETTING-STARTED.ja.md) | [Français](GETTING-STARTED.fr.md) | [Español](GETTING-STARTED.es.md) | [العربية](GETTING-STARTED.ar.md) | [简体中文](GETTING-STARTED.zh-Hans.md) | [繁體中文](GETTING-STARTED.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

This is a pre-release source checkout, not a released chat service. Use only
dummy data. No upload, push, account or real distribution key is needed.

## Choose your route

| Goal | Start | Prerequisite | Expected result |
| --- | --- | --- | --- |
| Try a screen on iOS | [SwiftUI example](../examples/ios/README.md) | Apple Silicon, full Xcode, XcodeGen, generated verified local SPM package | Two local peers exchange encrypted text and reject tampering |
| Try a screen on Android | [Java example](../examples/android/README.md) | JDK 17+, Python 3.9+, Android 36 SDK/build-tools36.1.0, verified arm64 AAR | Same flow on a dedicated emulator; test-only APK |
| Try in a browser | [Worker example](../examples/web/README.md) | Node 22+, built WASM package and its bundled dependencies | Same flow in Chromium; loopback assets only |
| Integrate into your application | [Usage](USAGE.md), [packages](PACKAGES.md) | Authenticated identities, encrypted DB and key custody | Durable state and outbox before network delivery |

## Read the flow

```mermaid
sequenceDiagram
 participant A as Alice (local)
 participant B as Bob (local)
 A->>B: Directly verify public identity pins
 B->>A: Public KeyPackage
 A->>B: Welcome
 A->>A: Prepare next state and encrypted message
 A->>B: Copy ciphertext only (in-memory relay)
 B->>B: Verify binding, decrypt, adopt ephemeral state
 B->>A: Encrypted reply
 A->>A: Verify reply; reject altered ciphertext
```

The examples keep both peers in one process, create fresh sessions each run, and
show fixed pass/fail text. They do not persist a resumable session or send a real
message. Do not copy their in-memory adoption into production: follow the atomic
DB/outbox/history transaction in [usage](USAGE.md). Empty returned state means
no replacement, not deletion. A failed CAS must never send provisional output.

## Where the SDK ends

The SDK supplies cryptographic operations, byte validation and provisional state.
The application supplies authentication, peer-key verification, relay access
control, HTTPS/WSS, encrypted persistence, account-generation fences, key recovery,
retention, UI and notification privacy. E2EE does not hide all metadata.

## Before a real release

Check [security](../SECURITY.md), [licenses](../LICENSE-SCOPE.md),
[validation](VALIDATION.md) and [release gates](RELEASE-GATES.md). A successful
sample is not an independent audit or approval to publish test-signed artifacts.
