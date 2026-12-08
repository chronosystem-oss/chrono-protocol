# Apple library integration

<!-- doc-languages:start -->
**English** | [日本語](APPLE-CANDIDATE.ja.md) | [Français](APPLE-CANDIDATE.fr.md) | [Español](APPLE-CANDIDATE.es.md) | [العربية](APPLE-CANDIDATE.ar.md) | [简体中文](APPLE-CANDIDATE.zh-Hans.md) | [繁體中文](APPLE-CANDIDATE.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

The current private candidate has `ChronoMLS.xcframework` and
`ChronoMedia.xcframework`, each with arm64 iOS-device and arm64 iOS-Simulator slices.
A local Swift Package and Swift actor wrapper are implemented; public SPM
distribution remains unpublished. See [packages and signing](PACKAGES.md). Minimum build target 17.0 is not minimum-OS runtime certification.

Headers are namespaced as `Headers/ChronoMLS` and `Headers/ChronoMedia` to avoid
Xcode output collisions when both libraries are consumed together. Native library
bytes are compared with input hashes during assembly. No signing key is shipped.

| Step | Entry point |
| --- | --- |
| Prepare signed upstream sodium source | `scripts/build_sodium_host.py`, then `scripts/build_sodium_mobile.py` for each target |
| Build target-native libraries | [Mobile reproduction](REPRODUCE-MOBILE.md) and `scripts/build_mobile_probes.py` |
| Assemble both candidates and notice sidecars | `scripts/package_apple_candidate.py` |
| Swift module/link test | `scripts/test_apple_modules.py`, `tests/apple_module_smoke.swift` |
| Explicit authorized phone test | [Physical procedure](PHYSICAL-ACCEPTANCE.md) |

```sh
python3 scripts/package_apple_candidate.py --device-libraries "$DEVICE_RELEASE"   --simulator-libraries "$SIMULATOR_RELEASE" --notices "$NOTICE_INVENTORY"
python3 scripts/test_apple_modules.py "$CANDIDATE" --simulator "$SIMULATOR_UUID"
```

These commands assemble/build/test; this document is not an execution receipt.
Candidates and generated signed test apps live under ignored `.cache`; certificates,
provisioning profiles, device identifiers and signed apps do not enter source
exports. The maintainer/user supplies authorized signing settings externally.

Existing acceptance includes isolated execution on two iPhones; see
[validation scope](VALIDATION.md). Keychain policy, file protection, worker lifetime,
atomic DB adoption and app lifecycle remain caller responsibilities.
