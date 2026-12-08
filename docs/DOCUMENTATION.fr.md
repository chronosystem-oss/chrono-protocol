# Inventaire et maintenance documentaire

<!-- doc-languages:start -->
[English](DOCUMENTATION.md) | [日本語](DOCUMENTATION.ja.md) | **Français** | [Español](DOCUMENTATION.es.md) | [العربية](DOCUMENTATION.ar.md) | [简体中文](DOCUMENTATION.zh-Hans.md) | [繁體中文](DOCUMENTATION.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](DOCUMENTATION.md) · 2026-12-08

L’anglais est la référence technique détaillée. Les locales suivent SafeTap : en/ja/fr/es/ar/zh-Hans/zh-Hant. Les écritures chinoises sont séparées ; prose arabe RTL, code LTR. Langue, pays et fuseau horaire sont distincts.

Les guides japonais complets existants sont conservés/corrigés. Les nouvelles éditions sont des guides sémantiques concis avec contrats essentiels, pas une traduction intégrale ligne par ligne des tableaux historiques. Code, commandes et diagrammes restent identiques ; historique détaillé lié en anglais. Pas de revue éditoriale indépendante par locuteurs natifs.

Modifiez le catalogue, régénérez puis vérifiez hachages sources, couverture, liens, code et export public. Ne modifiez ni LICENSE, originaux amont, preuves machine ni fixtures. Pas de nouveaux essais crypto/appareil/performance pour du texte ; ce travail n’autorise ni push ni publication.

Les instructions/configurations d’assistants restent locales, ignorées et non suivies par Git. L’export les refuse même dans la liste autorisée. Les attributions aux assistants sont contrôlées ; identifiants ordinaires et copyrights amont restent intacts.

## Exemples et diagrammes communs (originaux)

```mermaid
flowchart LR
 A[README] --> B[Locale index]
 B --> C[First conversation / examples]
 C --> D[Usage / platform contracts]
 D --> E[Scoped verification]
 E --> F[Security / licenses / release gates]
 classDef entry fill:#dbeafe,color:#111827
 classDef contract fill:#dcfce7,color:#111827
 class A,B,C entry
 class D,E,F contract
```

```sh
python3 scripts/localize_docs.py
python3 scripts/localize_docs.py --check
python3 scripts/check_docs.py
python3 scripts/check_source_hygiene.py
python3 -m unittest discover -s scripts/tests -p 'test_documentation.py' -v
python3 -m unittest discover -s scripts/tests -p 'test_public_source_export.py' -v
python3 scripts/verify_extraction.py
python3 scripts/export_public_source.py
```

