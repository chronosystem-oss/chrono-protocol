# Release setup — review draft

<!-- doc-languages:start -->
**English** | [日本語](SETUP.ja.md) | [Français](SETUP.fr.md) | [Español](SETUP.es.md) | [العربية](SETUP.ar.md) | [简体中文](SETUP.zh-Hans.md) | [繁體中文](SETUP.zh-Hant.md)

[Documentation](../docs/README.md)
<!-- doc-languages:end -->

Updated 2026-12-08. Preparation only. No publication is authorized by these files.
The target repository is `chronosystem-oss/chrono-protocol` and the target npm
name is `@chronosystem-oss/chrono-protocol`. Creating the repository does not
verify maintainer permissions, security settings, npm ownership or release
readiness. Publication requires a separate explicit owner decision. No remote
mutation is performed by these instructions.

Source publication and package distribution are decided separately (see
[release gates](../docs/RELEASE-GATES.md)). Publishing the source needs steps 1–3,
the source part of step 7 and step 8; steps 4–6 are needed only for packages.

1. Verify the selected organization/repository, maintainer permissions
   and backup owners. Keep signing/administrative accounts protected with 2FA.
2. Start public Git history from the reviewed exporter output, **never** the
   existing private Git history. Set the company commit identity explicitly.
3. Open the reporting channel together with publication, and verify it before
   announcing the release. GitHub offers private vulnerability reporting for
   public repositories, so: (a) create the repository private, check its contents,
   then make it public and enable private vulnerability reporting on it at once
   through the repository API (`PUT /repos/{owner}/{repo}/private-vulnerability-reporting`,
   repository admin); an organization default for new public repositories may be
   set instead, but it applies only to repositories created in the organization,
   not to transferred ones; (b) after the repository becomes
   public, confirm it is enabled under Settings, Advanced Security; (c) submit a
   test report from a separate account and check that maintainers are notified;
   (d) announce only after that. The response policy below (approved 2026-12-08)
   sets acknowledgement within 5 business days, not a contractual SLA.
4. Verify npm scope membership and configure npm trusted publishing/OIDC for the
   exact repository/workflow/environment. Keep `private:true` until publication
   is explicitly authorized. The Web payload bundles the pinned sodium runtime.
5. Confirm the Maven Central namespace. `jp.co.chrono` remains a local coordinate,
   not a claim that the company has verified `chrono.co.jp`. Configure approved
   Central credentials and external PGP identity before remote publication.
6. Select the Apple distribution identity and an independent artifact-signing key
   from external Keychain/CI secret storage. Do not generate or commit release
   keys through this preparation command. Pin public-key identity/version through
   a trusted channel; define key rotation/revocation and recovery ownership.
7. Review exact source/binary licenses, matching source offers and supported
   platform results. Complete `release/targets.json` only with actual evidence.
8. Run the manual source/Web CI workflows after remote setup, inspect results,
   verify signed payloads, then make a separate owner publication decision.
9. In the publication commit, update the status in
   [release gates](../docs/RELEASE-GATES.md) and `release/targets.json`.

```sh
python3 scripts/prepare_release.py --version 1.0.0-rc.1
```

This creates a source-only review archive and unresolved release plan under
ignored `.cache/release-preparation`. It neither creates GitHub resources nor
signs, pushes, uploads or publishes. The source subset is not a complete resolved
dependency source offer; use `prepare_source_offer.py` for that separate obligation.
The workflows are manual, read-only and contain no publish command or release
secret. Source preparation must itself succeed before any approval is sought.

## Maintainer response policy

Approved by the owner on 2026-12-08. Private reports should receive
acknowledgement within 5 business days where practicable. Triage impact, affected
versions and reproduction privately; agree a remediation/disclosure timeline with
the reporter. Do not request production keys
or plaintext. The owner verifies the reporting channel with a test report before
the release is announced. No stable production support or independent audit is
promised by this policy.

For a concrete review bundle add `--apple-package`, `--maven-repository` and
`--web-tarball`. The command assembles deterministic XCFramework ZIPs, a root SPM
manifest draft with real checksums, a local Maven tree and the npm tarball.
The draft references the approved repository name but its URLs are not uploaded
or resolved. Review/commit the root manifest in the new public Git history;
SwiftPM Git-URL consumers require a manifest at the repository root. Re-sign and
regenerate checksums after the real signing identities are configured. This is
not permission to publish ad-hoc/test-signed binaries.
