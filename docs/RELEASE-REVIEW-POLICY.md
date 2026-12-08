# Release review policy

<!-- doc-languages:start -->
**English** | [日本語](RELEASE-REVIEW-POLICY.ja.md) | [Français](RELEASE-REVIEW-POLICY.fr.md) | [Español](RELEASE-REVIEW-POLICY.es.md) | [العربية](RELEASE-REVIEW-POLICY.ar.md) | [简体中文](RELEASE-REVIEW-POLICY.zh-Hans.md) | [繁體中文](RELEASE-REVIEW-POLICY.zh-Hant.md)

[Documentation](README.md)
<!-- doc-languages:end -->

Independent external cryptography/key-management audit is optional and has not
been performed. This does not waive internal security review, known-defect
remediation, declared platform/artifact acceptance, dependency/license obligations,
private vulnerability reporting or explicit publication/release decisions.
Tests, maintainer review and automation must not be described as an external audit.

```mermaid
flowchart LR
 A[Internal review and defect remediation] --> B[Platform and artifact acceptance]
 B --> C[License and distribution checks]
 C --> D[Explicit release decision]
 E[Optional external audit] -.findings.-> A
 classDef required fill:#dcfce7,color:#111827
 classDef optional fill:#dbeafe,color:#111827
 class A,B,C,D required
 class E optional
```

Green: required release work. Blue: optional external input.
Current scope and unresolved items are listed in [release gates](RELEASE-GATES.md)
and [validation](VALIDATION.md). Minimum deployment settings do not substitute for
execution on the declared oldest OS. Historical reports remain unchanged in the
maintainer archive; they are not part of the public SDK distribution.
