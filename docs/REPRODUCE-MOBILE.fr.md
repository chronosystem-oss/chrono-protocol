# Reproduction mobile

<!-- doc-languages:start -->
[English](REPRODUCE-MOBILE.md) | [日本語](REPRODUCE-MOBILE.ja.md) | **Français** | [Español](REPRODUCE-MOBILE.es.md) | [العربية](REPRODUCE-MOBILE.ar.md) | [简体中文](REPRODUCE-MOBILE.zh-Hans.md) | [繁體中文](REPRODUCE-MOBILE.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](REPRODUCE-MOBILE.md) · 2026-12-12

Utilisez Rust 1.100.1 (les exécutions mobiles enregistrées utilisaient 1.99.1), les targets, Xcode complet et NDK 30 vérifié. Le minimum iOS 17.0 diffère du déploiement hôte 27.0. Android emploie le linker API 26 et l’alignement ELF 16KiB. Ne remplacez pas une sortie sodium existante ; séparez `CARGO_TARGET_DIR` par cible.

Créez simulateur/AVD dédiés et spécifiez UUID/serial. Suites natives, appels C externes et interopération sont des vérifications distinctes. Les exécutables `chrono_mls_interop`/`chrono_media_interop` échangent uniquement handshake public et ciphertext, jamais les snapshots privés. Nettoyez uniquement les espaces nouvellement créés et gardez les échecs.

## Contrats et précautions

Les résultats valent pour les entrées/versions/outils/conditions enregistrés. Réutilisez une preuve identique ; retestez le minimum affecté par changement, échec ou manque. Ne remplacez pas les échecs par des succès ; une modification de texte ne justifie pas de nouveaux essais crypto/appareil/performance.

## Exemples et diagrammes communs (originaux)

```sh
python3 scripts/build_sodium_mobile.py ios-sim
python3 scripts/build_sodium_mobile.py android
```

```sh
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-mls/Cargo.toml \
  -p chrono-protocol-mls-ffi --test product_protocol --no-run --message-format=json > "$OUTPUT/mls.jsonl"
cargo test --release --locked --target "$TARGET" --manifest-path core/e2ee-media/Cargo.toml \
  --test history06_contract --test history_ffi_contract --test cancel_contract \
  --no-run --message-format=json > "$OUTPUT/media.jsonl"
```

```sh
python3 scripts/test_mobile_native.py ios-sim --device "$SIMULATOR_UUID" \
  --artifacts "$IOS_OUTPUT/mls.jsonl" --artifacts "$IOS_OUTPUT/media.jsonl"
python3 scripts/test_mobile_native.py android --device "$EMULATOR_SERIAL" \
  --artifacts "$ANDROID_OUTPUT/mls.jsonl" --artifacts "$ANDROID_OUTPUT/media.jsonl"
```

```sh
python3 -O scripts/test_mobile_interop.py --simulator "$SIMULATOR_UUID" \
  --emulator "$EMULATOR_SERIAL" --ios-receipt "$IOS_PROBE_RECEIPT" \
  --android-receipt "$ANDROID_PROBE_RECEIPT"
python3 scripts/test_mobile_c_abi.py ios-sim "$IOS_RELEASE_DIRECTORY" --device "$SIMULATOR_UUID"
python3 scripts/test_mobile_c_abi.py android "$ANDROID_RELEASE_DIRECTORY" --device "$EMULATOR_SERIAL"
python3 -O -m unittest discover -s scripts/tests -p test_mobile_results.py -v
```


## Références

- [Portée des validations](VALIDATION.fr.md)
