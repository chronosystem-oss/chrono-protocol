# Reproduction sur hôte

<!-- doc-languages:start -->
[English](REPRODUCE-ACCEPTANCE.md) | [日本語](REPRODUCE-ACCEPTANCE.ja.md) | **Français** | [Español](REPRODUCE-ACCEPTANCE.es.md) | [العربية](REPRODUCE-ACCEPTANCE.ar.md) | [简体中文](REPRODUCE-ACCEPTANCE.zh-Hans.md) | [繁體中文](REPRODUCE-ACCEPTANCE.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](REPRODUCE-ACCEPTANCE.md) · 2026-10-29

Utilisez libsodium vérifié, locks épinglés et une nouvelle sortie possédée par le test. Sous macOS, choisissez Xcode complet et un `MACOSX_DEPLOYMENT_TARGET` cohérent ;27.0 est la condition hôte enregistrée, pas une promesse pour un ancien OS. Release garde `strip=none`, y compris pour les macros procédurales.

Ne retestez que la frontière affectée. Après écrasement d’une bibliothèque, figez ses hachages finaux et revérifiez les consommateurs C statiques/dynamiques. Les mesures mémoire imposent un cas par processus et contrôlent le nombre réel ainsi que les unités RSS : octets Darwin, kilo-octets Linux. Pas de nouveau benchmark pour du texte seul.

## Contrats et précautions

Les résultats valent pour les entrées/versions/outils/conditions enregistrés. Réutilisez une preuve identique ; retestez le minimum affecté par changement, échec ou manque. Ne remplacez pas les échecs par des succès ; une modification de texte ne justifie pas de nouveaux essais crypto/appareil/performance.

## Exemples et diagrammes communs (originaux)

```sh
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-mls/Cargo.toml -p chrono-protocol-mls-ffi --test product_protocol
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-media/Cargo.toml --test history06_contract
```

```sh
sh scripts/build_mls_mobile.sh ios-sim
sh scripts/build_mls_mobile.sh android
```


## Références

- [Reproduction mobile](REPRODUCE-MOBILE.fr.md)
- [Portée des validations](VALIDATION.fr.md)
