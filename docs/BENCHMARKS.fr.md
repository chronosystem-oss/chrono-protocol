# Mesures et limites

<!-- doc-languages:start -->
[English](BENCHMARKS.md) | [日本語](BENCHMARKS.ja.md) | **Français** | [Español](BENCHMARKS.es.md) | [العربية](BENCHMARKS.ar.md) | [简体中文](BENCHMARKS.zh-Hans.md) | [繁體中文](BENCHMARKS.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](BENCHMARKS.md) · 2026-10-29

Un essai historique unique sur hôte Release a chiffré 100,177,920B en 0.590s et déchiffré en 0.558s, avec un RSS maximal de 4,456,448B (4.25MiB) au chiffrement. Conditions : Rust 1.98.1, libsodium 1.0.22, chemin antérieur à l’extraction du SDK. Résultat encourageant, sans garantie pour le candidat actuel.

Dans l’application SafeTap distincte, 100000 éléments physiques : segment export 645.5→496.0s, restauration 705.0→497.1s. Temps muraux : création/export 1150.3s, restauration/comparaison 1011.0s, nettoyage 543.9s ; ils ne sont pas les durées des segments. Les bibliothèques produit originales et de minuscules images fictives donnent 26147306B d’archive claire, ni 5GB de médias ni 100000 livraisons MLS.

L’ancien essai a dépassé 1GiB ; le final a respecté la même limite mémoire. Les budgets de phase sont devenus 1800/1800/600s : changer un budget n’est pas accélérer. RSS est le maximum de vie du processus, pas l’allocation du seul chiffrement ni le footprint OS. Une seule mesure ne donne ni p50/p95, ni supériorité sur libsignal/LINE, ni extrapolation à tous les appareils.

## Contrats et précautions

Les résultats valent pour les entrées/versions/outils/conditions enregistrés. Réutilisez une preuve identique ; retestez le minimum affecté par changement, échec ou manque. Ne remplacez pas les échecs par des succès ; une modification de texte ne justifie pas de nouveaux essais crypto/appareil/performance.

## Références

- [`host-stream-exploratory-20261025.json`](benchmarks/host-stream-exploratory-20261025.json)
- [`native-memory-20261028.json`](benchmarks/native-memory-20261028.json)
- [Portée des validations](VALIDATION.fr.md)
- [`summary.json`](benchmarks/application-history-20261029/summary.json)
- [`before.json`](benchmarks/application-history-20261029/before.json)
- [Reproduction sur hôte](REPRODUCE-ACCEPTANCE.fr.md)
- [Validation physique Apple](PHYSICAL-ACCEPTANCE.fr.md)
