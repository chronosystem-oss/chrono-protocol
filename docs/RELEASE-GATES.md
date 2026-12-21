# Publication and product recommendation

<!-- doc-languages:start -->
**English** | [日本語](RELEASE-GATES.ja.md) | [Français](RELEASE-GATES.fr.md) | [Español](RELEASE-GATES.es.md) | [العربية](RELEASE-GATES.ar.md) | [简体中文](RELEASE-GATES.zh-Hans.md) | [繁體中文](RELEASE-GATES.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

Updated 2026-12-08. Source publication, package distribution and a stable
SDK/product recommendation are separate decisions. The owner approved source
publication on 2026-12-08; the repository is created private, checked, then made
public. No package upload has taken place.
`scripts/prepare_release.py` reports the missing source and package prerequisites
separately from the flags in `release/targets.json`.

## Source publication

| Prerequisite | Status |
| --- | --- |
| SDK source, tests and public dummy vectors | Separated from internal maintenance records; public export uses an exact allowlist and excludes the existing Git history |
| Repository ownership (`repository.ownershipVerified`) | Verified 2026-12-08: `chronosystem-oss` organization administered by the owner, 2FA required |
| Confidential vulnerability reporting (`security.privateVulnerabilityReportingVerified`) | Pending: enabled together with publication (organization default for new public repositories) and verified with a test report before the release is announced; see [release setup](../release/SETUP.md) |
| Maintainer response policy (`security.responsePolicyApproved`) | Approved 2026-12-08; see [release setup](../release/SETUP.md#maintainer-response-policy) |
| Source license review (`sourceLicenseReviewApproved`) | Own code MIT with SPDX headers; upstream terms preserved. Rust dependencies are MIT, Apache-2.0, BSD, ISC, MPL-2.0 (hpke-rs, unmodified) and aws-lc; none is GPL-only. Approved 2026-12-08 |
| Owner publication decision (`publicationAuthorized`) | Approved 2026-12-08 |

## Package distribution (after source publication)

| Prerequisite | Status |
| --- | --- |
| Platform packages/signatures | Local SPM/Swift, Gradle AAR/Maven and worker-only MLS/media/encrypted-storage WASM/npm candidates verified; disposable signing tests passed; see [packages](PACKAGES.md) |
| npm scope ownership and trusted publishing (`npm.ownershipVerified`) | Pending |
| Maven Central namespace (`maven.namespaceVerified`) | Pending |
| Apple and Maven PGP release identities, independent artifact key (`signing.*`) | Pending |
| Binary distribution license applicability (`distributionLicenseReviewApproved`) | Pending; bundled native runtimes need their notices, see [notices](DISTRIBUTION-NOTICES.md) |

## Technical acceptance

| Gate | Status |
| --- | --- |
| Native/platform acceptance | See [declared validation scope](VALIDATION.md); minimum iOS 17 runtime unresolved |
| App history/performance | Separate original-product 100k evidence passed; standalone substitution/mobile throughput not established |
| Local CI and protected release flow | CI runs locally only (`scripts/ci_linux.sh`); GitHub Actions is not used. Protected release configuration pending |
| Production recommendation | Not yet made; internal security/defect/platform/license acceptance remains required |

Independent external cryptographic audit is optional and has not been performed.
See [review policy](RELEASE-REVIEW-POLICY.md), [notices](DISTRIBUTION-NOTICES.md),
[benchmarks](BENCHMARKS.md) and [layout/publication boundary](LAYOUT.md).
Do not interpret successful packaging or a checksum as cryptographic/legal approval.
