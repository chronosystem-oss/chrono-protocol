# Validation physique Apple

<!-- doc-languages:start -->
[English](PHYSICAL-ACCEPTANCE.md) | [日本語](PHYSICAL-ACCEPTANCE.ja.md) | **Français** | [Español](PHYSICAL-ACCEPTANCE.es.md) | [العربية](PHYSICAL-ACCEPTANCE.ar.md) | [简体中文](PHYSICAL-ACCEPTANCE.zh-Hans.md) | [繁體中文](PHYSICAL-ACCEPTANCE.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](PHYSICAL-ACCEPTANCE.md) · 2026-10-29

Deux iPhones explicitement autorisés et une signature externe exécutent une application fictive isolée. La préparation n’installe rien ; xcodebuild peut enregistrer un identifiant de test dans le compte développeur. SafeTap et ses comptes restent intacts.

`smoke` couvre C/Swift, fichiers et Keychain déverrouillé ; `conversation`, deux pairs par téléphone ; `cross`, uniquement KeyPackage/Welcome/ciphertext publics entre téléphones. Aucun état privé ni texte clair n’est transféré. La protection vérifiée appartient au fichier d’entrée explicitement configuré par l’appelant, pas à toutes les sorties. Verrouillage, Push, Files et performances massives restent distincts.

## Contrats et précautions

Les résultats valent pour les entrées/versions/outils/conditions enregistrés. Réutilisez une preuve identique ; retestez le minimum affecté par changement, échec ou manque. Ne remplacez pas les échecs par des succès ; une modification de texte ne justifie pas de nouveaux essais crypto/appareil/performance.

## Exemples et diagrammes communs (originaux)

```mermaid
flowchart LR
 A[Candidate device slice] --> B[Cross-compile only]
 B --> C[Physical execution unverified]
 classDef pending fill:#fee2e2,color:#111827
 class A,B,C pending
```

```mermaid
flowchart LR
 A[Verify candidate hashes] --> B[Build isolated signed dummy app]
 B --> C[Explicit physical device]
 C --> D[MLS ABI and private file rejection checks]
 D --> E[Exact result and owned cleanup]
 classDef target fill:#dbeafe,color:#111827
 class A,B,C,D,E target
```

```sh
python3 scripts/prepare_apple_device_probe.py --candidate "$CANDIDATE" --team "$TEAM"
```

```sh
xcodebuild -project "$PREPARED/ChronoDeviceProbe.xcodeproj" \
  -scheme ChronoDeviceProbe -configuration Release \
  -destination "platform=iOS,id=$PHONE_A" \
  -derivedDataPath "$PREPARED/DerivedData" -allowProvisioningUpdates build
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode smoke
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode conversation
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode cross
```


## Références

- [Portée des validations](VALIDATION.fr.md)
