# Android Java example

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.md)
<!-- doc-languages:end -->

Requires JDK 17+, Python 3.9+, Android platform 36/build-tools36.1.0 and an arm64
emulator API 26+. Prepare a signed local SDK AAR using the [package guide](../../docs/PACKAGES.md).
Verify the artifact's signature with a separately trusted public key; SHA256 alone
does not establish publisher identity. No Maven Central release is assumed.

```sh
export JAVA_HOME=/path/to/jdk
export ANDROID_HOME=/path/to/android-sdk
python3 examples/android/build.py --aar /path/to/verified-sdk.aar --sha256 VERIFIED_SHA256
# Only when ready to use a dedicated emulator; substitute its serial and printed APK:
adb -s EMULATOR_SERIAL install -t /path/to/example.apk
adb -s EMULATOR_SERIAL shell am start -n jp.co.chrono.examples.protocol/jp.co.chrono.examples.DemoActivity
# After inspection, remove only this example:
adb -s EMULATOR_SERIAL uninstall jp.co.chrono.examples.protocol
```

The builder verifies the AAR hash/archive boundaries, preserves SDK notices,
creates a two-day disposable debug signature in ignored `.cache/`, and verifies
APK signature/16KiB alignment. It never installs/uploads. Launch and tap
**Run encrypted conversation**; expect delivery/reply and tamper/replay/routing
rejection. Crypto runs on a worker; repeated taps are blocked. No network permission.



Reproducible UI check (installs only on the explicitly selected dedicated emulator,
refuses preexisting example data, taps twice and removes its own installation):

```sh
python3 examples/android/check.py --serial EMULATOR_SERIAL --apk /path/to/example.apk
```

The check verifies the actual AVD name matches `Chrono_Protocol_Native_*`, uses a
UUID-owned XML dump path and never overwrites/deletes a shared fixed dump. The
builder hashes, validates and extracts the same immutable AAR byte snapshot.
