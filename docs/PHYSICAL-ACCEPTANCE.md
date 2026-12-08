# Physical Apple candidate acceptance — 2026-10-29

<!-- doc-languages:start -->
**English** | [日本語](PHYSICAL-ACCEPTANCE.ja.md) | [Français](PHYSICAL-ACCEPTANCE.fr.md) | [Español](PHYSICAL-ACCEPTANCE.es.md) | [العربية](PHYSICAL-ACCEPTANCE.ar.md) | [简体中文](PHYSICAL-ACCEPTANCE.zh-Hans.md) | [繁體中文](PHYSICAL-ACCEPTANCE.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

This lane executes the standalone candidate on an explicitly selected, authorized
physical iPhone. It does not replace SafeTap libraries, operate on application
accounts, contact a relay, publish packages, or establish independent audit approval.

## Before

```mermaid
flowchart LR
 A[Candidate device slice] --> B[Cross-compile only]
 B --> C[Physical execution unverified]
 classDef pending fill:#fee2e2,color:#111827
 class A,B,C pending
```

## After / intended acceptance

```mermaid
flowchart LR
 A[Verify candidate hashes] --> B[Build isolated signed dummy app]
 B --> C[Explicit physical device]
 C --> D[MLS ABI and private file rejection checks]
 D --> E[Exact result and owned cleanup]
 classDef target fill:#dbeafe,color:#111827
 class A,B,C,D,E target
```

Red is the original gap; blue is the intended test path, not a claimed result.

| Check | Expected |
| --- | --- |
| MLS bootstrap via packaged Swift/C modules | Success, separate nonempty state, exact free |
| Archive key derivation | Deterministic, distinct from dummy master |
| Private dummy media seal/open | Full original bytes equal |
| Wrong digest / key / owner binding | Rejected, no published plaintext output |
| Cancellation before publication | Cancel status, no output |
| Existing destination | Rejected; previous bytes unchanged |
| File protection | Real OS reports complete-until-first-authentication |
| Keychain | Fresh dummy item round-trip and exact-item deletion |
| Cleanup | Only fresh probe directory/item/app; no existing apps or data |

All data is generated public dummy data. Keep device identifiers, provisioning
profiles, signed binaries and raw device logs outside version control. Record
candidate/source/artifact hashes and actual results separately. Use new run IDs;
never replace original failures with successful retries.

This is an integration boundary smoke, not MLS conversation interoperability,
lock-state Keychain testing, large-device performance, every iOS version, or a
complete SafeTap UI/Push/Files release gate. Those scopes remain separate.

## Reproduction

Install XcodeGen and use a full Xcode developer directory. Candidate generation
must use the current namespaced-header packager. Set `CANDIDATE` to its private
output, `TEAM` to your authorized Apple development team, and `PHONE_A`/`PHONE_B`
to two explicitly authorized unlocked physical iPhones. No physical device is
selected by default. Preparation does not build or install:

```sh
python3 scripts/prepare_apple_device_probe.py --candidate "$CANDIDATE" --team "$TEAM"
```

Set `PREPARED` to the printed directory. Build and sign the isolated dummy app:

```sh
xcodebuild -project "$PREPARED/ChronoDeviceProbe.xcodeproj" \
  -scheme ChronoDeviceProbe -configuration Release \
  -destination "platform=iOS,id=$PHONE_A" \
  -derivedDataPath "$PREPARED/DerivedData" -allowProvisioningUpdates build
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode smoke
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode conversation
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode cross
```

Signing can register the fresh dummy app identifier/provisioning profile in your
Apple developer account. No certificates or provisioning profiles are published.
Successful modes remove exactly their newly installed app from each phone.
Failures retain receipts and owned apps for diagnosis; verify original absence
and installation records before removing only the failed run's exact app.

`smoke` executes packaged native calls, files and a fresh Keychain item on each
phone. `conversation` exercises two dummy MLS peers within each phone, including
routing tamper, ciphertext tamper and replay rejection. `cross` keeps one peer
on each phone. The host copies only allowlisted public KeyPackage/public-key,
Welcome and ciphertext JSON; no private MLS snapshot or plaintext is copied.
The fixture uses pinned public keys without a production enrollment service.

The historical `networkUsed:false` field means the app performs no network API
IO; USB/Wi-Fi device-control transport does carry the public fixture packets.
This does not establish live-server/WebSocket/Push behavior or offline/reconnect
semantics. The host ACK is a test-only file-transfer completion barrier, not a
messaging protocol acknowledgement. See [actual results](VALIDATION.md).

The file-protection assertion reads the Swift-created dummy input file whose
protection was explicitly requested by the caller. It does not certify a
platform-independent native API as providing an iOS file-protection policy for
all outputs. Key custody and file protection remain caller responsibilities.
The Keychain smoke runs unlocked; it is not a new locked-device denial test.
