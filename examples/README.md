# Local learning examples

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../docs/README.md)
<!-- doc-languages:end -->

[日本語](README.ja.md)

| Platform | Run | SDK used |
| --- | --- | --- |
| [iOS](ios/README.md) | SwiftUI app generated with XcodeGen | Local SPM / verified XCFrameworks |
| [Android](android/README.md) | Java Activity, SDK-tools APK build | Hash-pinned local AAR |
| [Web](web/README.md) | Browser page + module Worker | Built local WASM package |

Each example creates fresh Alice/Bob identities, directly pins their public keys,
exchanges a key package and Welcome, encrypts a dummy message, copies only its
ciphertext to the other participant, decrypts it and verifies an encrypted reply.
Tampering is rejected. Pins and routing values are public demo fixtures, not real
accounts. Success screens show only fixed status text, not keys/state/ciphertext.
A repeated run starts a fresh conversation; buttons reject concurrent taps.

**Run security features** (second button) checks, on fresh dummy identities:

| Step | What it shows |
| --- | --- |
| 1 Safety number and QR | Both sides get the same 60 digits; Bob's 65-byte QR verifies; a QR made with a swapped key does not |
| 2 Call key | The MLS exporter (`group_export_secret`) gives both sides the same 32-byte key |
| 3 Key update | `update` → `merge` / `receive_control` moves both sides from epoch 1 to 2; the call key changes; a message sent after the update is delivered, and the pre-update state cannot read it |
| 4 Group of 3 | `roster_*`: Carol's message is read by Alice and Bob; a Commit received with the wrong roster is rejected; after Carol is removed she can neither send nor read new messages |
| 5 Unused KeyPackages | `inspect_key_packages` lists Dave's three unconsumed KeyPackages; `discard_key_packages` deletes two of them (a stale revision and an unknown reference are rejected); a Welcome for a discarded package cannot be joined, one for the kept package can |
| 6 Sealed envelope | `sealed_key_rotate` / `sealed_key_verify` / `seal_envelope` / `open_envelope`: Grace's signed envelope key verifies (a forged version does not); Frank's MLS message is wrapped for Grace's mailbox, opened and then authenticated by MLS; another mailbox cannot open it; a message sent in epoch 1 still opens after a Commit to epoch 2 |

Each step writes one fixed line to the screen and to the platform log (iOS
`Logger` subsystem `jp.co.chrono.examples`, Android logcat tag `ChronoExample`,
Web console prefix `[chrono-example]`). Lines contain only step names, counts,
epochs and rejection statuses — never keys, state, ciphertext, safety-number
digits, exporter output or plaintext. Sender anonymity, rate limits and resend
after re-establishment belong to the server/app and are not shown here.

## Large group (10,000 members)

A command-line example puts 10,000 members, each with its own identity key, into one
roster group. Rust is the only prerequisite:

```sh
cargo run --release --locked --manifest-path core/e2ee-mls/Cargo.toml \
  --features large-roster --example large_group
```

The creator adds everybody in ten Commits. Twenty members spread over all ten batches
really join, process every later Commit, decrypt messages and must derive the same
exporter secrets; a key update, a removal, a tampered message and a 10,001st member are
checked too. The other members are in the tree but do not join. The two arguments are
the members and the members that join: `-- 2000 10` is a small run, `-- 10000 1000` is
what the recorded test does in about 15 minutes, and `-- 10000 9999` lets everybody join
(1 hour 55 minutes on an Apple M1 Pro). Members replay one after another on up
to six threads, so more of them take longer but no more memory (about 3 GB).

The `large-roster` feature raises the limits for this example and its test only. The
library, the iOS, Android and Web packages and the C ABI allow 1,000 members, and no phone
or relay was measured with 10,000.

`python3 scripts/collect_mls_evidence.py` runs the same group as a test, together with
the MLS working group's test vectors and the interoperability tests in
`tests/mls-conformance`, and writes the logs below `.cache/mls-evidence/`.

## Scope of the app examples

**Learning scope:** both participants live in one process and all session state
is ephemeral. There is no real relay, persisted session, account authentication,
push, attachment picker or backup UI. No credentials or real signing keys are
required. Do not adapt the memory-only state adoption into a production app:
production must atomically persist prepared state/outbox/history before network
send, authenticate identity/device pins and ACKs, fence account generations and
securely store keys. See [integration guide](../docs/USAGE.md) and
[Web encrypted persistence](../packages/web/README.md). Memory/GC copies cannot
be guaranteed erased. Never log private material.

Build outputs and disposable debug keys stay under ignored `.cache/`; public
source export includes only the sources and instructions. These examples do not
publish packages, install on physical devices, or change SafeTap.
