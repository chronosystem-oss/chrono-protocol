# iOS SwiftUI example

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.md)
<!-- doc-languages:end -->

Requires an Apple Silicon Mac (current SDK candidate contains arm64 only), full Xcode, XcodeGen and prepared local Apple SDK artifacts. No published
SPM URL is assumed. First follow [Apple package preparation](../../docs/PACKAGES.md)
to place the verified XCFrameworks in `packages/apple/Artifacts/` (ignored).
Alternatively copy this example next to the generated candidate's `package/`
and change `packages.ChronoProtocol.path` in project.yml to that verified package.

```sh
cd examples/ios
xcodegen generate
xcodebuild -project ChronoProtocolDemo.xcodeproj -scheme ChronoProtocolDemo \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath ../../.cache/examples-ios CODE_SIGNING_ALLOWED=NO build
open ChronoProtocolDemo.xcodeproj
```

Select a dedicated simulator and Run. Tap **Run encrypted conversation**.
Expected: established session, encrypted delivery/reply and tamper rejection.
No development-team or distribution-signing identity is embedded. This recipe
uses simulator signing only. iOS 17 is the deployment target, not a claim that
this example has been executed on every supported OS.



The generated scheme also includes `DemoUITests`: use Xcode Test or replace
`build` in the command with `test` and supply a dedicated arm64 simulator's
explicit destination ID. It taps the actual button twice and retains a screenshot.
