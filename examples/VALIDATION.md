# Example validation — 2026-10-29

<!-- doc-languages:start -->
**English** | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | [繁體中文](VALIDATION.zh-Hant.md)

[Documentation](../docs/README.md)
<!-- doc-languages:end -->

| Example / boundary | Actual check | Result |
| --- | --- | --- |
| iOS SwiftUI / local SPM | arm64 iOS 26.5 dedicated simulator; UI test taps twice, fresh handshake/delivery/reply and tamper rejection | 1 UI test passed, 0 failures; screenshot retained in private xcresult |
| Android Java / local AAR | arm64 API 36 dedicated emulator; exact AAR hash, Java compile, APK signature/16KiB alignment; UI button twice | Passed; newly installed example removed |
| Web / built WASM package | Chromium actual page/button, two short-lived Workers; encrypted delivery/reply, tamper/replay/routing rejection | 2 fresh runs passed |
| Public-source boundary | Updated exact allowlist, guarded export; extraction hashes; 8 affected exporter tests | Passed; generated binaries/keys/history excluded |

No physical devices, real accounts, relay, deployment, push or publication were used.
This is sample acceptance, not a new audit, performance benchmark or full production
persistence test. iOS 17, Intel simulator, other browsers and all Android versions
were not tested in this change. Reuse existing core/SDK evidence for unchanged code.

## Reproduction

Use each platform README and the checked-in iOS UITest, Android `check.py` and Web
`check.mjs`. SDK build/signature preparation is a prerequisite. Use an explicitly
selected dedicated simulator/emulator. Android refuses a preexisting example to
preserve its data. No production signing material is stored in source.

## Initial failures retained

- Android's first compile had a duplicate helper declaration; removed, then rebuilt.
- Generic iOS simulator build requested x86_64 while this candidate is arm64-only;
  restricted sample architecture to arm64 and documented Apple Silicon requirement.
- Initial local browser command selected the build output parent rather than its
  `package/` directory; corrected the command/docs and added startup file checks.
- Android UI inspection found system-bar overlap; added safe insets/no action bar.
- iOS screenshot inspection found legacy launch-size clipping; enabled generated launch-screen metadata and rechecked the full-size rendered screen.
- Fresh-run status was made explicit so repeat checks cannot accept stale success.
- Android smoke-check package lookup initially treated an absent package as a
  subprocess failure; switched to listing installed packages before installation.

Final affected builds and UI runs above passed after those fixes. Original local
logs stay private; only aggregate results and SHA256 references appear here.

## Private evidence digests

- iOS final UI log: `85aa92d089218046fbfb58ee381cb9bd60ffda44b2f5fdcf08545405bc259c24`
- Android final build/signature log: `de6c537063b49395ae86370e9f870d77e7bcdbbea12437d982d816b6ba62c5dc`
- Android final UI log: `ad9e3984007dc5aacb8ef9550a5378d6bcfd1d6448ee36f46b604afc3a9b6679`
- Web final UI log: `794e9b8afaf7e0811513e0f5e836ba6f1b55d1c3a5425e1787a79f1e49091294`

## Security features — 2026-11-07

Added the **Run security features** button (safety number/QR, exporter call key,
key update, group of 3 with removal) to all three examples; the original
conversation button and its checks are unchanged. Local SDK packages were rebuilt
from source `6dde6de` (core unchanged since `f9c11d3`) into ignored `.cache/`.

| Example / boundary | Actual check | Result |
| --- | --- | --- |
| Host C ABI prototype | Same request sequence through `st_mls_evaluate_separate` on a host build | All steps as expected, including the rejections (status 4 wrong roster/stale state, status 2 removed member) |
| Web / rebuilt WASM | Chromium: conversation button twice, features button twice, lifecycle checks; four step lines on screen equal the `[chrono-example]` console lines | Passed |
| iOS / rebuilt local SPM | arm64 iOS 26.5 dedicated simulator: both UI tests passed (0 failures); `Logger` lines for both runs captured with `log stream` | Passed; simulator deleted afterwards |
| Android / rebuilt AAR | AAR hash matched its receipt; `javac -Werror` compile, APK signature/16KiB alignment; arm64 API 31 dedicated emulator: `check.py` conversation button twice, features button twice, four `ChronoExample` logcat lines | Passed; example removed and AVD deleted afterwards. New API 36.1/37 AVDs first hung during boot on this host (exit 139); the cause was the connection to the shared netsim instance, not load or HVF. With `-feature -Uwb -feature -WiFiPacketStream -feature -NetsimWebUi -feature -NetsimCliUi` they boot, and `check.py` passed on API 36 and API 37 as well |
| Private material in logs | Checks reject digit runs of 6+ and byte arrays in every step line | Passed on Web, iOS and Android |

Initial failures retained:

- Web step 3 first failed: the code expected `update` to report epoch 2, but it
  reports the Commit's epoch 1; epoch 2 appears after `merge`/`receive_control`.
- iOS first failed Swift 6 concurrency checks (a non-Sendable global, then a
  closure crossing actors); fixed by a function value and returning the step lines.

Private evidence digests: Web check `162388a56cd9934c83aab996a25d18bcbed00e89af7f9199bdebe6d145129be5`,
iOS UI test `307d106604f926f2b327835ccd94b4629738a2a28c5cd440fa20ffc5b9c36056`,
iOS log stream `0c73e8535321c9c0f88404634c3dbc78331721a666e5ea34d11fd7de259505d8`,
Android build `bf50dfa4d11a177485b1fade4a5fca56298c6d708589cd9e45f9533f1ee3c168`,
Android check `0e59528fcc69339dafbe708bada123d57cd777f43b2041238211e68ac3e27112`.

Re-run after the core fixes of commits `8568eb1` and `e558046` (roster join
configuration, exact-size secret JSON, wiped partial copies when decoding secret
bytes): packages rebuilt from `e558046`; Web check passed with identical output,
the Web package unit tests passed (6), iOS UI tests passed (2, 0 failures) on a
new dedicated iOS 26.5 simulator, and Android `check.py` passed on a new dedicated
arm64 API 31 emulator; both virtual devices were deleted. Android check
`0e59528fcc69339dafbe708bada123d57cd777f43b2041238211e68ac3e27112` (identical
output), iOS UI test `29b8bf1a129d180d55721017030eeafcb3b911ef5600ec51d04d3241afc63ca5`.

Fifth feature (2026-11-08): **Unused KeyPackages** (`inspect_key_packages` /
`discard_key_packages`, commit `4290ca8`) was added to all three examples as step
5/5; the screens also became scrollable. Packages from `f203658`/`1098886` (the
core is unchanged since `f203658`): Web `check.mjs` passed with five step lines;
iOS UI tests passed (2, 0 failures) on a new dedicated iOS 26.5 simulator, with the
`packages/apple/Artifacts` from 2026-11-05 replaced by the current build first (the
old copy had been left in the ignored directory); Android `check.py` passed on a
new dedicated arm64 API 36.1 emulator after dismissing a system "Bluetooth keeps
stopping" dialog that hid the app on the first attempt (not counted). Both virtual
devices were deleted. Step 5 reports a stale revision rejected (status 6), an
unknown reference rejected (status 2) and a Welcome for a discarded package
rejected (status 3). iOS UI test log `5811848a475a8d17afb400b1def82af9cc688f708442ee64bd4456c726e97ed3`, Android check log `6d5549cc7c569f2dca84a83b88b47818ae32cb418b31fa5b08fb7e7a9267c714`.

Sixth feature (2026-11-08): **Sealed envelope** (sender hiding S2, commit `dc986a5`:
`sealed_key_rotate` / `sealed_key_verify` / `seal_envelope` / `open_envelope`, and
three kept past epochs) was added to all three examples as step 6/6. Packages
rebuilt from `dc986a5`: Web `check.mjs` passed with six step lines and the Web
package unit tests passed (7); iOS UI tests passed (2, 0 failures) on a new
dedicated iOS 26.5 simulator, all six lines visible on the screenshot; Android
`check.py` passed on a new dedicated arm64 API 36.1 emulator. Both virtual devices
were deleted. Step 6 reports a forged key version rejected (status 3), another
mailbox rejected (status 3) and an epoch 1 message read after a Commit to epoch 2.
The first Web run timed out because step 6 redeclared variable names used by
earlier steps (`published`, `forged`); renamed in all three examples before any
counted run. Web check log `150c6dbe2fc1fbcc296b45dc6d8622bb4e7b0c3c4937d39a5da7ed64e868eafb`, iOS UI test log `847dd3dd0b919891a37b9d9ab16fe802468f23eec45122e0a1d3eef8a5cca18a`, Android check log `ffe800f3ebce8f50e2fe3fcef564024f6f6edbe2c9f22fa21a5599d8e9ccc7e4`.

Step 6 update (2026-11-08, sender hiding S3f, commit `f7fee8c`): `sealed_key_rotate`
now takes the mailbox and returns a 32-byte access key in `secret`, and
`sealed_key_verify` checks the mailbox and access key with the envelope key. All
three examples pass them. Web package rebuilt from `f7fee8c`: `check.mjs` passed
with the same six step lines. The iOS and Android examples were **not run** after
this change. Web check log `150c6dbe2fc1fbcc296b45dc6d8622bb4e7b0c3c4937d39a5da7ed64e868eafb`.

## All three examples after the past-epoch change — 2026-11-11

All three examples were run again with SDK code that matches HEAD `5b32289` (it
changed only a Rust test after `5280482`). This closes the iOS and Android gap
left after `f7fee8c`.

- iOS: SwiftPM package built from `5280482`, on a new dedicated iOS 26.5
  simulator. `DemoUITests` passed 2 of 2. The OS log shows 12 step lines, two of
  them `6/6 Sealed envelope`, and no failure line.
- Android: the AAR built from `5280482` (SHA-256 `50c3cfeb…10a4`), on a new
  dedicated arm64 API 36.1 emulator. `check.py` passed: two conversation runs, two
  feature runs, and 12 `ChronoExample` lines, two of them step 6.
- Runs 2 and 3 failed in `uiautomator` right after launch, before any cryptography:
  `null root node` and a `UiAutomation` connection timeout. The host was heavily
  loaded at the time (load average above 700). Run 4 passed.
- Web: `scripts/build_web_package.py` failed at HEAD. The wasm32 build passed
  `std::time` values where OpenMLS expects `web_time` (E0308). This came from the
  past-epoch change in `9ce203b`.
- After the fix in `7fbe152`, the rebuilt Web package passed `check.mjs`. The
  `packages/web` tests also passed: 7 of 7, plus types and browser.
- Both virtual devices were deleted.
- Log digests:
  - Web check log `150c6dbe2fc1fbcc296b45dc6d8622bb4e7b0c3c4937d39a5da7ed64e868eafb`.
  - Android check log `ffe800f3ebce8f50e2fe3fcef564024f6f6edbe2c9f22fa21a5599d8e9ccc7e4`.
  - iOS UI test log `b0190d01a0047d8be3a995d3804e8c5a1d97bdc1b7b1ff0e40b7f796c32af4db`.
- The Web and Android check logs contain only fixed result lines. They are byte
  for byte the same as the earlier runs, so their digests repeat.
