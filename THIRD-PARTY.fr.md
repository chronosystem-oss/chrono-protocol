# Dépendances tierces

<!-- doc-languages:start -->
[English](THIRD-PARTY.md) | [日本語](THIRD-PARTY.ja.md) | **Français** | [Español](THIRD-PARTY.es.md) | [العربية](THIRD-PARTY.ar.md) | [简体中文](THIRD-PARTY.zh-Hans.md) | [繁體中文](THIRD-PARTY.zh-Hant.md)

[Documentation](docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](THIRD-PARTY.md) · 2026-10-29

Conservez licences et provenance des patches OpenMLS provider/credential/storage, ed25519-dalek et curve25519-dalek. Une version Cargo.lock n’identifie pas seule les sources modifiées : utilisez les hachages du manifeste. Sodium 1.0.22 est construit séparément depuis une source signée.

L’ancien inventaire Cargo 199 est conservateur ; std/compiler-builtins Rust, runtime NDK et JS Web sont des graphes distincts. Web embarque libsodium-wrappers-sumo/libsodium-sumo0.8.4 et textes ISC, avec runtime 1.0.22 vérifié. Collecter tous les textes ne vaut pas approbation d’applicabilité. Ne traduisez ni n’écrasez les originaux légaux/amont.

## Contrats et précautions

Conservez LICENSE anglais et textes légaux/copyright amont. La traduction guide sans relicencier les dépendances en MIT ni supprimer obligations/offres de sources. Collecter mécaniquement des notices ne valide pas leur applicabilité.

## Références

- [`notice-inventory.json`](provenance/notice-inventory.json)
- [`manifest.json`](notices/runtime/manifest.json)
- [`MPL-2.0.txt`](notices/MPL-2.0.txt)
- [Notices et offre de sources](docs/DISTRIBUTION-NOTICES.fr.md)
- [Portée des validations](docs/VALIDATION.fr.md)
- [Paquets et signatures](docs/PACKAGES.fr.md)
