# Organisation et publication

<!-- doc-languages:start -->
[English](LAYOUT.md) | [日本語](LAYOUT.ja.md) | **Français** | [Español](LAYOUT.es.md) | [العربية](LAYOUT.ar.md) | [简体中文](LAYOUT.zh-Hans.md) | [繁體中文](LAYOUT.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](LAYOUT.md) · 2026-10-29

`core/` contient Rust partagé, `packages/{apple,android,web}` les adaptateurs et `examples/{ios,android,web}` les démonstrations. Tests, vecteurs, scripts et provenance conservent les preuves reproductibles. Préservez les relations entre workspaces et lockfiles.

Les archives de maintenance, ancien arbre et bundle Git restent privés. Ne publiez jamais l’historique Git actuel : exportez seulement la liste exacte de `PUBLICATION.json` avec `export_public_source.py`. Excluez caches, clés, applications signées, données personnelles et AGENTS.md. Les binaires appartiennent aux actifs de version, pas au code source.

Les instructions/configurations d’assistants restent locales, ignorées et non suivies par Git. L’export les refuse même dans la liste autorisée. Les attributions aux assistants sont contrôlées ; identifiants ordinaires et copyrights amont restent intacts.

## Contrats et précautions

Préversion sans recommandation de production. Audit externe facultatif et non effectué ; revue interne, défauts, validation, licences et signalement privé restent requis. Publication source et distribution formelle sont séparées.

## Exemples et diagrammes communs (originaux)

```text
chrono-protocol/
  core/                   Shared Rust components, C ABI and upstream patches
    e2ee-mls/
    e2ee-media/
    e2ee-protocol/
    e2ee-ratchet-contract/
  packages/
    apple/                Swift actor and local Swift Package (SPM)
    android/              JNI/Java adapter, AAR and local Maven package
    web/                  Worker-only MLS/media and encrypted storage
  tests/                  Cross-language/platform consumers and dummy probes
  test-vectors/           Public dummy protocol vectors
  scripts/                Build, package, verification and export tools
  docs/                   Usage, architecture and benchmark guides
  provenance/             Source hashes and notice inventory
  notices/                Preserved upstream legal texts
  PUBLICATION.json        Exact public-source membership
  .cache/                 Ignored generated outputs; never published
```

```sh
python3 scripts/export_public_source.py
```


## Références

- [Critères de publication](RELEASE-GATES.fr.md)
- [`LAYOUT-VERIFICATION.json`](../provenance/LAYOUT-VERIFICATION.json)
- [Paquets et signatures](PACKAGES.fr.md)
- [Exemples d’apprentissage](../examples/README.fr.md)
