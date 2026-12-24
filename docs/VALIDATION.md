# Validation scope — 2026-10-29

<!-- doc-languages:start -->
**English** | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | [繁體中文](VALIDATION.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

This page summarizes existing acceptance. It is not a new test run, independent
security audit, production recommendation or publication approval. Historical
receipts and failed attempts are retained privately by maintainers. Public
benchmark aggregates are retained separately under `docs/benchmarks`.

| Boundary | Recorded result | Limits |
| --- | --- | --- |
| Native and foreign callers | Host/Linux native tests, C static/shared and C++ consumers, bounded malformed input and FIFO rejection | Functional testing does not prove constant-time behavior or complete memory erasure |
| Apple native | Simulator/Swift consumption and isolated Release apps on iPhone 11 Pro/13Pro, iOS 26.7.1 | Real peer MLS exchange and 4MiB media checks; not a full application/Push/Files test |
| Android native/JNI | Dedicated arm64 API 26/API 35 checks, including 16KiB-page kernel and fresh AAR-consuming test app | Not every OS/device/work-profile combination; full key custody belongs to the caller |
| Interoperation | Bidirectional public dummy MLS/media fixtures across virtual platforms | No production enrollment or relay claim |
| Application history | Separate SafeTap simulator and representative physical 100k acceptance | Original product native inputs, not replacement by this standalone candidate; [benchmarks](BENCHMARKS.md) |
| Oldest iOS runtime | Build minimum 17.0; official 17 runtime execution unresolved | Current 26.x device execution does not certify 17.0 |
| Dependency review | Locked dependencies, local provider patches; last recorded scan had no known vulnerability findings and one unmaintained warning RUSTSEC-2026-0173 | Historical scan snapshot, not a claim of current zero vulnerabilities; toolchain/runtime graph differs from Cargo graph |
| Distribution | Cargo/sodium/runtime/MPL notice assembly and complete-source preparation checked | Exact license applicability review, release configuration remain open; CI runs locally only |
| MLS conformance (2026-12-23) | 14 test-vector cases of the MLS working group (16 files) pass with the locked OpenMLS 0.9.2 over the vendored crates; one group shared with unmodified OpenMLS 0.10.0 and mls-rs 0.58.2 on suite 0x0010, in all three creator roles | The vectors cover suites 0x0001–0x0003 here; none exists for 0x0010, which rests on the interoperability runs and the HPKE vector. Conformance is not a security proof |
| 10,000-member roster group (2026-12-23) | Host release test with raised budgets: ten Commits, 1,000 members spread evenly over all batches joined, decrypted and derived equal exporter secrets; update, removal and refusals checked. One run of the example did the same with all 9,999 invited members in 1 hour 55 minutes ([record](../provenance/MLS-ALL-MEMBERS-20261223.json)) | One host replayed the members, six at a time; the library, packages and C ABI allow 1,000 members; no phone or relay measurement |
| 1,000-member roster group (2026-12-24) | Default limits: 999 members invited by one Commit (2.7 MB, Welcome 2.7 MB) all joined, decrypted and derived equal exporter secrets on a host, an Android emulator and an iOS simulator; the C ABI test covers the invitation, a join, a key update and both size bounds | The state of a busy group is projected from 24 members (about 35 MB as JSON of the 64 MiB allowed); no physical device or relay |
| Independent cryptographic audit | Not performed; optional | Internal tests/review are not an independent audit |

Use [host reproduction](REPRODUCE-ACCEPTANCE.md), [mobile reproduction](REPRODUCE-MOBILE.md)
and [physical Apple procedure](PHYSICAL-ACCEPTANCE.md) for new scoped verification.
Record exact source/lock/tool/artifact inputs and failed results; do not modify
historical receipts to certify changed files. Layout-only changes are verified
by source hashes, package checks and affected Python tests, not by rerunning
unchanged cryptography or actual-device suites.

[Local platform packages and signature verification](PACKAGES.md).

Run `python3 scripts/collect_mls_evidence.py` to repeat the last three dated rows on a host; the
recorded run for 1.38.1 is in [MLS-EVIDENCE-1.38.1-20261224.json](../provenance/MLS-EVIDENCE-1.38.1-20261224.json),
the one for 1.38.0 in [MLS-EVIDENCE-20261224.json](../provenance/MLS-EVIDENCE-20261224.json) and
the one before the limit was raised is in [MLS-EVIDENCE-20261223.json](../provenance/MLS-EVIDENCE-20261223.json).

## Final scoped review and corrections — 2026-10-29

Three parallel review lanes covered native boundaries, platform/sample behavior,
and packaging/documentation. The native read-only review found no confirmed new
cryptographic/state defect in the inspected paths; it was not a new independent
audit or a repeat of unchanged physical/performance acceptance.

| Boundary | Finding and correction | Focused proof |
| --- | --- | --- |
| Package signing and verification | A mutable manifest path could be swapped between reading and minisign. Sign/verify now use private snapshots of the exact intended bytes and reject changed root inputs. | Real disposable-key/minisign regressions retain before-failure and after-success |
| Signed Apple consumption | Bind the subsequently read receipt and native hashes to the verified signed inventory. | Changed receipt/payload and missing signed membership rejected |
| Source/package/review copy | Replace broad tree copying with allowlisted/verified bytes; reject assistant configs, private files, symlinks and changed inputs. | Subtree and review-tree regressions |
| Browser storage reads | Observe both request and readonly-transaction promises, preventing a handled read failure from leaving an unhandled global rejection. | Abort injected for heads and records; committed state unchanged |
| Web sample lifecycle | Reset worker, timer, button and stale callbacks on pagehide/failure; allow fresh execution after restoration. | Two real conversations plus seven lifecycle checks |
| Android sample inputs and cleanup | Validate/extract the same immutable AAR bytes; verify dedicated AVD name; use fresh UUID-owned XML paths. | Pure IO/ADB regressions, no new device run |
| Source-hygiene checker | Refuse absent files, path escapes and symlinks rather than falsely reporting clean. | Four narrow regression cases |
| Packaged documentation | Include seven README locales; keep sibling links local and use versioned source-tag links for cross-guide references. | Local rendering/link-membership tests; remote URLs remain unverified future references |
| Chinese text | Correct the simplified-Chinese typo in the learning example description. | Regenerated locale edition and documentation drift/link checks |

The [review receipt](../provenance/FINAL-REVIEW-20261029.json) records the exact
scope and aggregate results. Existing native/compiler receipts remain historical.
Generated package candidates must be refreshed for changed JS, docs and packaging;
this review does not authorize push, publication or production activation.
