# Portée des validations

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | **Français** | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | [繁體中文](VALIDATION.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](VALIDATION.md) · 2026-12-23

Les preuves couvrent hôte/Linux, C statique/dynamique et C++, entrées malformées bornées, rejet FIFO et échanges MLS/média entre OS virtuels. Deux iPhones isolés et Android arm64 API 26/35, dont noyau 16KiB, ont été vérifiés. Les paquets Rust 1.99.1 et exemples ont leurs propres preuves virtuelles.

iOS 17 reste un minimum de compilation non certifié à l’exécution. Toutes configurations, Push, Files, verrouillage et récupération réelle ne sont pas couverts. Un ancien scan indiquait zéro vulnérabilité correspondante et l’avertissement de maintenance RUSTSEC-2026-0173 ; il ne garantit pas la sécurité actuelle. Ne relancez pas cryptographie et appareils pour une modification documentaire.

La revue ciblée finale a corrigé les échanges de manifeste lors des signatures, les fichiers locaux dans les paquets, les erreurs de lecture et le retour de page Web, ainsi que les frontières d’entrée/nettoyage Android. Les régressions ciblées ont été vérifiées ; cryptographie et performances physiques inchangées n’ont pas été répétées. Les paquets contiennent sept README ; les liens croisés visent le tag source de la même version et fonctionnent une fois ce tag poussé.

Le 23/12/2026 : 14 cas de vecteurs officiels du groupe de travail MLS (16 fichiers, suites 0x0001 à 0x0003) et interopérabilité avec OpenMLS 0.10.0 non modifié et mls-rs 0.58.2 sur la suite 0x0010. Un groupe roster de 10 000 membres a été vérifié sur hôte avec des limites relevées ; les 9 999 membres invités ont tous rejoint, déchiffré et obtenu les mêmes clés. Aucun vecteur officiel n’existe pour 0x0010 ; ce n’est ni une preuve de sécurité ni un audit. La bibliothèque et les paquets acceptent 1 000 membres.

## Contrats et précautions

Les résultats valent pour les entrées/versions/outils/conditions enregistrés. Réutilisez une preuve identique ; retestez le minimum affecté par changement, échec ou manque. Ne remplacez pas les échecs par des succès ; une modification de texte ne justifie pas de nouveaux essais crypto/appareil/performance.

## Références

- [Mesures et limites](BENCHMARKS.fr.md)
- [`MLS-ALL-MEMBERS-20261223.json`](../provenance/MLS-ALL-MEMBERS-20261223.json)
- [Reproduction sur hôte](REPRODUCE-ACCEPTANCE.fr.md)
- [Reproduction mobile](REPRODUCE-MOBILE.fr.md)
- [Validation physique Apple](PHYSICAL-ACCEPTANCE.fr.md)
- [Paquets et signatures](PACKAGES.fr.md)
- [`MLS-EVIDENCE-1.38.1-20261224.json`](../provenance/MLS-EVIDENCE-1.38.1-20261224.json)
- [`MLS-EVIDENCE-20261224.json`](../provenance/MLS-EVIDENCE-20261224.json)
- [`MLS-EVIDENCE-20261223.json`](../provenance/MLS-EVIDENCE-20261223.json)
- [`FINAL-REVIEW-20261029.json`](../provenance/FINAL-REVIEW-20261029.json)
