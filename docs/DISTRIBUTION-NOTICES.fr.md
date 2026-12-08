# Notices et offre de sources

<!-- doc-languages:start -->
[English](DISTRIBUTION-NOTICES.md) | [日本語](DISTRIBUTION-NOTICES.ja.md) | **Français** | [Español](DISTRIBUTION-NOTICES.es.md) | [العربية](DISTRIBUTION-NOTICES.ar.md) | [简体中文](DISTRIBUTION-NOTICES.zh-Hans.md) | [繁體中文](DISTRIBUTION-NOTICES.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](DISTRIBUTION-NOTICES.md) · 2026-10-29

Assemblez après vérification SHA256 Cargo, sodium signé, std/compiler-builtins Rust, NDK et texte MPL, sans modifier les textes amont. Exigez chemins relatifs canoniques, fichiers réguliers et liste exacte ; refusez ajouts, absences et modifications. L’APK hérite des notices de l’AAR consommé.

Ces inventaires conservateurs ne sont ni SBOM lié exact ni avis juridique. L’export public seul n’est pas l’offre complète de sources : celle-ci inclut Cargo patché et sodium et résout hors ligne avec Cargo home vide. Pour des notices seules, vérifiez l’artefact consommateur et les textes plutôt que refaire la cryptographie inchangée.

Les instructions/configurations d’assistants restent locales, ignorées et non suivies par Git. L’export les refuse même dans la liste autorisée. Les attributions aux assistants sont contrôlées ; identifiants ordinaires et copyrights amont restent intacts.

## Contrats et précautions

Conservez LICENSE anglais et textes légaux/copyright amont. La traduction guide sans relicencier les dépendances en MIT ni supprimer obligations/offres de sources. Collecter mécaniquement des notices ne valide pas leur applicabilité.

Les résultats valent pour les entrées/versions/outils/conditions enregistrés. Réutilisez une preuve identique ; retestez le minimum affecté par changement, échec ou manque. Ne remplacez pas les échecs par des succès ; une modification de texte ne justifie pas de nouveaux essais crypto/appareil/performance.

## Exemples et diagrammes communs (originaux)

```mermaid
flowchart LR
 C[Cargo notice inventory plus sodium] --> A[Apple sidecar]
 O[Own MIT plus references] --> B[Android AAR]
 R[Rust standard library / NDK runtime materials] --> G[Uncollected runtime notices]
 classDef old fill:#fee2e2,stroke:#b91c1c,color:#111827;
 class C,A,O,B,R,G old;
```

```mermaid
flowchart LR
 C[Hash-verified Cargo and sodium texts] --> N[Distribution notice tree]
 R[Hash-verified runtime capsule] --> N
 N --> A[Apple sidecar and complete source offer]
 N --> B[AAR assets then consuming APK assets]
 B --> V[Exact names and bytes plus unchanged native/code evidence]
 classDef fixed fill:#dcfce7,stroke:#15803d,color:#111827;
 class C,R,N,A,B,V fixed;
```

