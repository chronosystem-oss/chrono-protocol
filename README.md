# Chrono Protocol

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](docs/README.md)
<!-- doc-languages:end -->

MLS-based end-to-end encryption components for messaging, attachments and
portable message history, written in Rust with C and mobile integration layers.
Originally developed for SafeTap by Chronosystem Co., Ltd.

> **Pre-release — documentation updated 2026-12-08.**
> Not recommended for production. No independent cryptographic integration
> or key-management audit has been performed. An external audit is optional, not
> a release prerequisite. Passing tests is not a security audit.

## What it provides

- An MLS integration based on OpenMLS, including prepared state and persistence contracts.
- Post-quantum key exchange: the single MLS ciphersuite uses hybrid ML-KEM-768 + X25519
  (draft-ietf-mls-pq-ciphersuites code point 0x0010), designed so that traffic recorded today
  cannot be decrypted later by a quantum computer ("harvest now, decrypt later"). Sealed
  envelopes use the same hybrid KEM. Signatures remain classical Ed25519; see
  [How it compares](#how-it-compares) for the limits.
- Typed, bounded message payloads and attachment/history/roster codecs.
- Authenticated file streams and portable encrypted history archives using libsodium.
- C ABI, Swift/SPM and Android AAR/Maven packaging candidates.
- Web Workers with native-compatible media and owner-scoped encrypted IndexedDB storage.
- Public dummy test vectors, boundary tests and reproducible verification scripts.

chrono-protocol combines established cryptographic libraries; it does not introduce
new cryptographic primitives. It builds on OpenMLS, RustCrypto and libsodium.
Rust crates are named `chrono-protocol-*`. The C ABI functions use the `st_mls_*` prefix.
Research-only libsignal comparisons and pairwise ratchet implementations are
outside this repository's scope; `core/e2ee-ratchet-contract` keeps only the public
framing and transition contract of an earlier pairwise (Olm) profile.

## How it compares

Chrono Protocol is **not a new cryptographic protocol**. It is an integration of the
IETF Messaging Layer Security protocol (MLS, [RFC 9420](https://www.rfc-editor.org/rfc/rfc9420))
through OpenMLS, with typed payloads and media/history formats around it. The table
compares this repository with the end-to-end encryption that three messaging apps
document publicly. It lists only what each source states; "not stated" means the
cited source does not say, not that the feature is absent. Checked 2026-11-05.

| | Chrono Protocol (this repository) | LINE (Letter Sealing v2) | Signal (Signal Protocol) | WhatsApp (Signal Protocol) |
| --- | --- | --- | --- | --- |
| Basis | MLS (RFC 9420, IETF standard) via OpenMLS; one ciphersuite, `MLS_128_MLKEM768X25519_AES128GCM_SHA256_Ed25519` (0x0010) | LINE's own design (ECDH over Curve25519, AES-256-GCM) | X3DH/PQXDH and Double Ratchet; SPQR (Triple Ratchet) rolling out | Signal Protocol |
| 1:1 text | E2EE | E2EE | E2EE | E2EE |
| Group text | MLS groups of up to 1,000 members (add/remove, every member pinned against the roster your service expects). 1,000 is a budget of this library for message and state sizes, not an MLS limit; a [10,000-member example](examples/README.md#large-group-10000-members) runs with a raised budget. SafeTap currently uses 1:1 only | E2EE for groups of up to 50 | E2EE | E2EE (Sender Keys) |
| Photos, video, files | E2EE (libsodium authenticated streams) | E2EE (1:1 and groups of up to 50) | E2EE | E2EE |
| 1:1 calls | No calling in this library. The MLS exporter (`group_export_secret`, RFC 9420 §8.5) can derive per-call media keys; SafeTap uses it for call E2EE behind a server flag that is still off | E2EE | E2EE | E2EE |
| Group calls | No calling in this library. The same exporter works for roster groups (tested with dummy frames only) | Transport encryption only | E2EE | E2EE (keys reset when participants change) |
| Forward secrecy | Provided by MLS (RFC 9420 §16) | **Not supported** | Yes | Yes |
| Post-compromise security | Provided by MLS once members commit key updates. SafeTap iOS sends an own update on the GSMA RCC.16 v3.0 intervals (7–30 days or 50 messages); not yet released | Not stated | Yes | Not stated |
| Post-quantum | Key exchange: hybrid ML-KEM-768 + X25519 (draft-ietf-mls-pq-ciphersuites-07 suite 0x0010, submitted to the IESG; HPKE KEM checked against the draft-ietf-hpke-pq-05 vector). Signatures stay classical (Ed25519). Message encryption uses AES-128-GCM (128-bit keys, NIST category 1), and the Privacy Pass tokens for sealed envelopes use classical blind RSA 2048 (authorization only). Code point 0x0010 comes from a vendored OpenMLS patch (`openmls_traits`); if the draft assigns a different code point, this version stops interoperating with implementations that follow it. Not yet released | Not stated | PQXDH (2023), SPQR with ML-KEM 768 (from 2025) | Not stated in white paper v10 |
| Sender metadata | Hidden from the relay when the app sends sealed envelopes (`seal_envelope`: HPKE with the same hybrid KEM; Privacy Pass tokens for anonymous rate limits; see [usage](docs/USAGE.md)). Visible to the relay otherwise | Not stated | Sealed Sender hides the sender (2018) | Not stated |
| Backup | Portable encrypted history archive | LY Premium Backup (SGX, 2025-06) | Optional E2EE Secure Backups (Android beta 2025-09; all platforms with iOS 8.30, 2026-09) | Optional E2EE backup (announced 2021-09) |
| Source code | MIT for own code, upstream licenses retained ([license scope](LICENSE-SCOPE.md)); pre-release | Not checked | Public (AGPL-3.0) | Not checked |
| Independent audit | **Not performed** | Not checked | Not checked | Not checked |

Sources: [RFC 9420](https://www.rfc-editor.org/rfc/rfc9420), [draft-ietf-mls-pq-ciphersuites](https://datatracker.ietf.org/doc/draft-ietf-mls-pq-ciphersuites/), [draft-ietf-hpke-pq](https://datatracker.ietf.org/doc/draft-ietf-hpke-pq/);
[LINE Encryption Report 2025](https://www.lycorp.co.jp/en/privacy-security/security/transparency/encryption-report/2025/),
[LINE Encryption Overview v2.2](https://www.lycorp.co.jp/en/privacy-security/line-encryption-whitepaper-ver2.2.pdf);
Signal [SPQR](https://signal.org/blog/spqr/), [PQXDH](https://signal.org/blog/pqxdh/),
[Sealed Sender](https://signal.org/blog/sealed-sender/), [group calls](https://signal.org/blog/group-calls/),
[Secure Backups](https://signal.org/blog/introducing-secure-backups/), [backups year in review](https://signal.org/blog/backup-improvements/),
[Signal-Server](https://github.com/signalapp/Signal-Server);
[WhatsApp Encryption Overview v10](https://www.whatsapp.com/security/WhatsApp-Security-Whitepaper.pdf),
[WhatsApp E2EE backups](https://engineering.fb.com/2021/09/10/security/whatsapp-e2ee-backups/).

## Usage and performance

| Guide | Contents |
| --- | --- |
| [Usage and feature matrix](docs/USAGE.md) | Local setup, iOS/Android entry points, message/attachment/history support and caller responsibilities |
| [Benchmark matrix](docs/BENCHMARKS.md) | Native memory measurements, separate SafeTap physical 100k timings/RSS, conditions and unmeasured comparisons |

Historical host Release measurements of the native media path processed about 100 MB
in 0.59 s for encryption and 0.56 s for decryption, with a 4.25 MiB seal-process peak RSS.
These encouraging results and the separate application improvements are explained
with their exact scope in the [performance strengths](docs/BENCHMARKS.md#performance-strengths).
They are observations, not a current-candidate speed guarantee.

[Platform packages and signing](docs/PACKAGES.md) / [各環境のパッケージと署名](docs/PACKAGES.ja.md).

## Components

| Path | Responsibility |
| --- | --- |
| `core/e2ee-protocol` | Typed payloads and attachment/history/roster codecs |
| `core/e2ee-mls` | Restricted MLS profile and state/persistence contracts |
| `core/e2ee-mls/ffi` | C ABI, headers and boundary tests |
| `core/e2ee-media` | Authenticated file streams and portable history archives |
| `core/e2ee-ratchet-contract` | Public framing and transition contracts |
| `packages/apple` | Swift actor / local SPM package |
| `packages/android` | JNI / Java AAR / local Maven package |
| `packages/web` | Worker-only MLS, media and encrypted IndexedDB |
| `test-vectors` | Public, dummy-only contract vectors |

Each component has its own Cargo workspace and lockfile. Preserve these dependency
resolutions; extraction history and subsequent candidate updates are recorded in
[source manifest](provenance/SOURCE-MANIFEST.json).

## Integration responsibilities

This is a set of components, not a complete chat application or relay server.
The integrating application must provide authenticated identity/device binding,
server-side authorization, secure key storage, replay handling, and atomic
persistence/CAS of prepared state, outbox and history. Protect network transport
as well; E2EE does not replace transport security or metadata access controls.

Start with [architecture](docs/ARCHITECTURE.md),
[Apple packaging](docs/APPLE-CANDIDATE.md) and
[Android JNI integration](docs/ANDROID-BINDING.md). Candidate packaging is not a
published SDK installation channel. SafeTap iOS Staging now consumes the local SPM candidate, verified by a focused
iOS 26.5 Simulator run (32 tests, no skips) on 2026-10-30. A two-iPhone smoke and ciphertext-relay run using the same SPM package also
passed. Normal SafeTap Staging chat also passed in both directions on these phones
through the staging server, with receiver rendering and scoped ciphertext/ACK
checks. Full UI/Push/Files coverage and Production adoption remain unverified.

## Local verification

Prerequisites: Rust 1.100.1 (pinned build toolchain; declared MSRV remains 1.91), Python 3.9+ and a C toolchain. Run from the repository
root. These initial checks do not compile code; offline metadata requires the
locked dependencies to be available locally:

```sh
python3 scripts/verify_extraction.py
python3 -m unittest discover -s scripts/tests -v
for crate in e2ee-protocol e2ee-ratchet-contract e2ee-mls e2ee-media; do
  cargo metadata --locked --offline --format-version 1 \
    --manifest-path "core/$crate/Cargo.toml" > /dev/null
done
```

For native tests, install `minisign` and build the pinned, signed libsodium source
into the ignored local cache. The helper does not install it globally:

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

Use the [host reproduction guide](docs/REPRODUCE-ACCEPTANCE.md) and
[mobile reproduction guide](docs/REPRODUCE-MOBILE.md) for platform prerequisites
and dedicated virtual devices. CI runs locally only; GitHub Actions is not used.
`sh scripts/ci_linux.sh` runs the shared Linux entry point in the pinned
container. Reuse matching evidence and rerun only
checks affected by a change, failure or missing case.

## Verification status

Checked on 2026-12-23 and 2026-12-24 on a macOS arm64 host:

| Area | Result | Limits |
| --- | --- | --- |
| MLS conformance | 14 official test-vector cases of the MLS working group passed (16 files, suites 0x0001–0x0003). On suite 0x0010, which this library uses, it shared one group with unmodified OpenMLS 0.10.0 and with mls-rs 0.58.2 | No official vectors exist for 0x0010. This is not a security proof or an audit |
| 10,000-member group | Passed with raised budgets: all 9,999 invited members joined, followed every later change, decrypted and derived the creator's exporter secrets ([one run of 1 hour 55 minutes](provenance/MLS-ALL-MEMBERS-20261223.json)). The repeatable test does the same with 1,000 of them in about 15 minutes | One computer replayed the members, six at a time; no phone or relay was measured. The library and its packages allow 1,000 members |
| 1,000-member group | With the default limits, one Commit invited 999 members; all of them joined, decrypted and derived the creator's exporter secrets. The largest Commit and Welcome take 2.7 MB of the 4 MiB allowed | Run on a host, an Android emulator and an iOS simulator, not on phones or through a relay |

Repeat these checks with `python3 scripts/collect_mls_evidence.py`. See the
[recorded run](provenance/MLS-EVIDENCE-1.38.1-20261224.json) and the
[10,000-member example](examples/README.md#large-group-10000-members).

On 2026-11-05, host Rust tests, C/C++ ABI smoke, FFI mutation and FIFO checks were
re-run for the current packages; on 2026-12-24 the shared CI entry point, which includes them,
passed for 1.38.1 in the pinned Linux container. Physical-device acceptance has not been repeated for them.
On 2026-11-07 the current Android AAR, rebuilt from source, ran the example app (encrypted conversation and security features) on dedicated arm64 API 31, API 36 and API 37 emulators; physical devices have not been repeated for the current packages.

As of 2026-10-29:

| Area | Recorded scope |
| --- | --- |
| Native core and ABI | Host/Linux tests, C static/shared consumers and bounded malformed-input checks |
| Apple | Native simulator execution, Swift consumption and isolated two-iPhone MLS/media/Keychain execution; iOS 17 runtime provisioning unresolved |
| Android | Dedicated arm64 API 26 and API 35 runtime checks, including a 16 KiB-page kernel; not every OS/device combination |
| Interoperability | Bidirectional MLS/media dummy fixtures between virtual platforms |
| Distribution notices | Hash-verified Cargo, libsodium, Rust-runtime, NDK and MPL notice collection/assembly; exact applicability review pending |
| Large history | Separate SafeTap simulator and representative iPhone 13 Pro runs: 100,000 logical items passed fixed budgets, full comparison and cleanup with original product native inputs; see the benchmark matrix |

The history fixture uses small public dummy media, not 100,000 MLS deliveries or
large real photos/videos. The separate physical result is application-level evidence; it does not validate
substitution of this SDK candidate or establish its standalone mobile throughput. Historical failures remain in the
evidence. See [validation scope](docs/VALIDATION.md),
[release gates](docs/RELEASE-GATES.md) and [source layout](docs/LAYOUT.md)
for exact scope, publication boundaries and remaining work.

## Security and contributions

Read [SECURITY.md](SECURITY.md) before reporting a vulnerability. Do not put keys,
plaintext messages, credentials or personal data in public reports. Report
vulnerabilities privately through the repository's Security tab (Report a vulnerability).
See [CONTRIBUTING.md](CONTRIBUTING.md) for development rules and review requirements.

Source publication and a production recommendation are separate decisions.
Remaining technical acceptance, license obligations and remote release
configuration are not closed by this README or by an MIT license. See the
[release review policy](docs/RELEASE-REVIEW-POLICY.md) for the optional audit disclosure.

## License

Chronosystem-authored code, tests, adapters, scripts and documentation are licensed
under the [MIT License](LICENSE). The English license is authoritative; a
[Japanese reference translation](LICENSE.ja.md) is provided for convenience.

Vendored code and dependencies retain their own licenses. MIT does not relicense
them. Preserve applicable notices and source/distribution obligations; see
[license scope](LICENSE-SCOPE.md), [third-party notices](THIRD-PARTY.md) and
[distribution notice assembly](docs/DISTRIBUTION-NOTICES.md).

[Runnable learning examples](examples/README.md): iOS, Android and browser; local dummy conversations, no relay or production credentials.
