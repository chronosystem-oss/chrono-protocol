# Intégration Apple

<!-- doc-languages:start -->
[English](APPLE-CANDIDATE.md) | [日本語](APPLE-CANDIDATE.ja.md) | **Français** | [Español](APPLE-CANDIDATE.es.md) | [العربية](APPLE-CANDIDATE.ar.md) | [简体中文](APPLE-CANDIDATE.zh-Hans.md) | [繁體中文](APPLE-CANDIDATE.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](APPLE-CANDIDATE.md) · 2026-10-29

ChronoMLS/ChronoMedia sont des XCFrameworks arm64 appareil et simulateur. Les en-têtes ont des espaces de noms distincts pour éviter les collisions. Comparez les hachages d’entrée/après assemblage et joignez les notices.

Génération SPM, test module/link Swift et essai physique autorisé sont distincts. Le minimum de compilation 17.0 ne certifie pas iOS 17. Ne versionnez ni binaires, certificats, profils ni identifiants d’appareil. Keychain, protection des fichiers, transaction DB et cycle de vie appartiennent à l’hôte.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Vérifiez version attendue et liste exacte ; épinglez la clé publique par une voie indépendante de l’artefact. Checksum et identité signée sont distincts. Une signature jetable/ad-hoc n’est pas une signature officielle. Aucun secret, certificat ou token dans le code.

## Exemples et diagrammes communs (originaux)

```sh
python3 scripts/package_apple_candidate.py --device-libraries "$DEVICE_RELEASE"   --simulator-libraries "$SIMULATOR_RELEASE" --notices "$NOTICE_INVENTORY"
python3 scripts/test_apple_modules.py "$CANDIDATE" --simulator "$SIMULATOR_UUID"
```


## Références

- [Paquets et signatures](PACKAGES.fr.md)
- [Reproduction mobile](REPRODUCE-MOBILE.fr.md)
- [Validation physique Apple](PHYSICAL-ACCEPTANCE.fr.md)
- [Portée des validations](VALIDATION.fr.md)
