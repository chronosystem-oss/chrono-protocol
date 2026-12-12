# Reproduce native mobile acceptance

<!-- doc-languages:start -->
**English** | [日本語](REPRODUCE-MOBILE.ja.md) | [Français](REPRODUCE-MOBILE.fr.md) | [Español](REPRODUCE-MOBILE.es.md) | [العربية](REPRODUCE-MOBILE.ar.md) | [简体中文](REPRODUCE-MOBILE.zh-Hans.md) | [繁體中文](REPRODUCE-MOBILE.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

Read [validation scope](VALIDATION.md) first. Use only new disposable virtual devices and
public dummy inputs. Scripts refuse existing sodium build output and write each
runtime/probe/C result to a new UUID in ignored .cache. Preserve failures.

## Tool and source preparation

Use the pinned Rust 1.100.1 build toolchain (declared MSRV remains 1.91; the recorded mobile runs used 1.99.1) with aarch64-apple-ios-sim and aarch64-linux-android targets, full
Xcode, verified NDK 30 and Android SDK/emulator. Existing tools were used; scripts
do not install global tools, download an emulator image or touch real devices.
Choose explicit DEVELOPER_DIR and MACOSX_DEPLOYMENT_TARGET (host acceptance 27.0),
set CARGO_PROFILE_RELEASE_STRIP=none and CARGO_BUILD_JOBS=2. The host procedural
macro strip fix is required independently of the iOS deployment target.

Build/verify the host sodium source as in README before using:

```sh
python3 scripts/build_sodium_mobile.py ios-sim
python3 scripts/build_sodium_mobile.py android
```

Android requires ANDROID_NDK_HOME. Cross-build flags follow the target settings
in the pinned upstream source and [official libsodium installation guidance](https://doc.libsodium.org/installation)
(checked 2026-10-28). These are focused arm64 builds, not a claim to have executed
the upstream all-platform packaging scripts. No cryptographic primitives changed.

## Exact native suites

Select one target environment per build, with distinct CARGO_TARGET_DIR values.
For iOS set IPHONEOS_DEPLOYMENT_TARGET=17.0 and SAFETAP_SODIUM_LIB_DIR to
.cache/sodium-mobile/ios-sim/install/lib (absolute path).
For Android use .cache/sodium-mobile/android/install/lib and the NDK API 26
aarch64-linux-android26-clang for CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER and
CC_aarch64_linux_android, plus llvm-ar for AR_aarch64_linux_android. Set
CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS to
`-C link-arg=-Wl,-z,max-page-size=16384`.

With TARGET=aarch64-apple-ios-sim or aarch64-linux-android and a fresh OUTPUT
directory, build the precise executable descriptions:

```sh
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-mls/Cargo.toml \
  -p chrono-protocol-mls-ffi --test product_protocol --no-run --message-format=json > "$OUTPUT/mls.jsonl"
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-media/Cargo.toml \
  --test history06_contract --test history_ffi_contract --test cancel_contract \
  --no-run --message-format=json > "$OUTPUT/media.jsonl"
```

Create/boot a dedicated chrono-protocol-native-* simulator and Chrono_Protocol_Native_*
AVD. Explicitly select their UUID/serial; never use adb's default device selection.
The caller provides ADB when it is not on PATH.

```sh
python3 scripts/test_mobile_native.py ios-sim --device "$SIMULATOR_UUID" \
  --artifacts "$IOS_OUTPUT/mls.jsonl" --artifacts "$IOS_OUTPUT/media.jsonl"
python3 scripts/test_mobile_native.py android --device "$EMULATOR_SERIAL" \
  --artifacts "$ANDROID_OUTPUT/mls.jsonl" --artifacts "$ANDROID_OUTPUT/media.jsonl"
```

## Interoperation and final external C callers

In each matching target environment, run build_mobile_probes.py ios-sim or
android. This builds distinctly named `chrono_mls_interop` and `chrono_media_interop`
examples, records their hashes and then seals the libraries. Distinct names avoid
the historical shared `mobile_interop` basename collision. Keep the printed two receipt paths:

```sh
python3 -O scripts/test_mobile_interop.py --simulator "$SIMULATOR_UUID" \
  --emulator "$EMULATOR_SERIAL" --ios-receipt "$IOS_PROBE_RECEIPT" \
  --android-receipt "$ANDROID_PROBE_RECEIPT"
python3 scripts/test_mobile_c_abi.py ios-sim "$IOS_RELEASE_DIRECTORY" --device "$SIMULATOR_UUID"
python3 scripts/test_mobile_c_abi.py android "$ANDROID_RELEASE_DIRECTORY" --device "$EMULATOR_SERIAL"
python3 -O -m unittest discover -s scripts/tests -p test_mobile_results.py -v
```

Never transfer *-private.json fixture snapshots; the runner's allowlist only
permits the public handshake/wire and dummy ciphertext/digest files. Dummy
plaintext snapshot storage is not an application implementation example.

After successful runs, scripts remove only their newly created Android UUID
namespaces. Stop the dedicated simulator/AVD after collecting results. Failed
namespaces and logs stay available for diagnosis; do not remove unrelated data.

Record target library and input hashes, build/header/ELF inspection, OS versions,
page size and exact case counts in a fresh local receipt.
31-case native acceptance, C linkage and cross-OS interoperation remain separate
from app adapters, 16KiB-page runtime, minimum-OS coverage and physical OS gates.
