# Politique de revue

<!-- doc-languages:start -->
[English](RELEASE-REVIEW-POLICY.md) | [日本語](RELEASE-REVIEW-POLICY.ja.md) | **Français** | [Español](RELEASE-REVIEW-POLICY.es.md) | [العربية](RELEASE-REVIEW-POLICY.ar.md) | [简体中文](RELEASE-REVIEW-POLICY.zh-Hans.md) | [繁體中文](RELEASE-REVIEW-POLICY.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](RELEASE-REVIEW-POLICY.md) · 2026-10-29

L’audit indépendant externe de cryptographie et gestion des clés est facultatif et non effectué. Revue interne, correction des défauts, validation des OS/artefacts annoncés, obligations de licence, canal privé et décision explicite restent requis. Ni tests automatisés ni revue des mainteneurs ne sont un audit externe.

## Contrats et précautions

Préversion sans recommandation de production. Audit externe facultatif et non effectué ; revue interne, défauts, validation, licences et signalement privé restent requis. Publication source et distribution formelle sont séparées.

## Exemples et diagrammes communs (originaux)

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


## Références

- [Critères de publication](RELEASE-GATES.fr.md)
- [Portée des validations](VALIDATION.fr.md)
