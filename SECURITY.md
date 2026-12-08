# Security policy — publication preparation

<!-- doc-languages:start -->
**English** | [日本語](SECURITY.ja.md) | [Français](SECURITY.fr.md) | [Español](SECURITY.es.md) | [العربية](SECURITY.ar.md) | [简体中文](SECURITY.zh-Hans.md) | [繁體中文](SECURITY.zh-Hant.md)

[Documentation](docs/README.md)
<!-- doc-languages:end -->

No release is currently supported for production use. No independent external audit of the cryptographic integration, key lifecycle
or release artifacts has been performed. On 2026-10-29 the owner removed that
audit from mandatory release criteria; it remains optional. Do not describe
the project as independently audited. Internal security review, known-defect
remediation and technical acceptance remain required. Functional test success
is not a security audit. See [release review policy](docs/RELEASE-REVIEW-POLICY.md).

## Reporting a vulnerability

Report vulnerabilities privately through GitHub private vulnerability reporting:
the repository's **Security** tab, then **Report a vulnerability**. The channel is
enabled when the repository becomes public and is checked with a test report
before the release is announced. Do not post private keys, real message contents
or exploit details in public issues. The maintainer response policy is in
[release setup](release/SETUP.md#maintainer-response-policy).


Use public dummy keys and minimized reproductions in ordinary tests. A future
security advisory must identify the affected version/source/artifact and keep
upstream issues distinct from integration defects.


Browser scope: `BrowserVault` authenticates storage rows and enforces generation/
CAS boundaries; it does not authenticate the caller. An IndexedDB-stored
non-extractable CryptoKey is not hardware custody and does not protect against
malicious same-origin code or complete browser-profile theft. External-key mode
avoids persisting that key; unlock/recovery and a full-database rollback anchor
remain host responsibilities.

Integrators must derive vault owner/device scope from authenticated admission,
never a URL parameter. Close/invalidate old handles and UI callbacks on account
changes; use destructive revoke only with an appropriate history/recovery policy.
A namespace argument alone is not authorization.
