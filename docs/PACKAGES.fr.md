# Paquets et signatures

<!-- doc-languages:start -->
[English](PACKAGES.md) | [日本語](PACKAGES.ja.md) | **Français** | [Español](PACKAGES.es.md) | [العربية](PACKAGES.ar.md) | [简体中文](PACKAGES.zh-Hans.md) | [繁體中文](PACKAGES.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](PACKAGES.md) · 2026-12-12

Apple utilise un paquet SPM local généré, avec actor Swift et deux XCFrameworks. Android écrit un AAR vérifié et son POM dans Maven local. Le tarball npm Web contient ESM, types, WASM et dépendances sodium épinglées. Aucun registre n’a reçu de publication.

Rust 1.99.1 a reconstruit séparément iOS appareil/simulateur et Android. Quatre tests SPM, un APK consommant réellement l’AAR Maven et les échanges bidirectionnels message/média ont été vérifiés sur des appareils virtuels dédiés. Node/Chromium Worker ont vérifié les pièces jointes natives et la base chiffrée hors ligne : CAS, annulation, rollback et révocation. Cela ne certifie ni le plus ancien OS ni les performances physiques.

Minisign signe version, liste exacte des fichiers et hachages. Épinglez la clé publique par une voie indépendante et vérifiez la version attendue. Somme SwiftPM, signature Apple, PGP Maven et provenance npm/OIDC ont des rôles distincts. Une clé fictive/ad-hoc n’est pas une identité de publication. Finalisez le paquet, signez, puis régénérez ZIP et sommes finales.

La revue ciblée finale a corrigé les échanges de manifeste lors des signatures, les fichiers locaux dans les paquets, les erreurs de lecture et le retour de page Web, ainsi que les frontières d’entrée/nettoyage Android. Les régressions ciblées ont été vérifiées ; cryptographie et performances physiques inchangées n’ont pas été répétées. Les paquets contiennent sept README ; les liens croisés visent le tag source de la même version et fonctionnent une fois ce tag poussé.

La version est `1.38.1`. La préparation SwiftPM utilise le tag Git des sources `v1.38.1` ; Package.swift ne contient pas de champ de version du paquet. Les releases GitHub ne contiennent que les sources ; aucun paquet n'a été publié dans un registre.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Vérifiez version attendue et liste exacte ; épinglez la clé publique par une voie indépendante de l’artefact. Checksum et identité signée sont distincts. Une signature jetable/ad-hoc n’est pas une signature officielle. Aucun secret, certificat ou token dans le code.

Préversion sans recommandation de production. Audit externe facultatif et non effectué ; revue interne, défauts, validation, licences et signalement privé restent requis. Publication source et distribution formelle sont séparées.

## Exemples et diagrammes communs (originaux)

```sh
# Collect complete legal materials, after the native sodium setup in existing guides.
python3 scripts/collect_notices.py --fetch-missing
# Keep NOTICE_INVENTORY as the inventory.json path printed above.

# Apple: native candidate assembly remains in package_apple_candidate.py.
python3 scripts/prepare_apple_package.py "$APPLE_CANDIDATE" \
  --unsigned-test-input --codesign-identity -
# Use the generated package path with SwiftPM/Xcode, not the source directory
# whose ignored Artifacts/ inputs have not been prepared.

# Android: native input is the exact candidate AAR from build_android_binding.py.
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar="$ANDROID_CANDIDATE_AAR" \
  -PchronoCandidateSHA256="$ANDROID_CANDIDATE_SHA256" \
  -PchronoUnsignedLocalCandidate=true

# Web: wasm32 target + exact wasm-bindgen CLI must be installed first.
python3 scripts/build_web_package.py --notices "$NOTICE_INVENTORY"
```

```sh
# Secret key file comes from external local/CI secret storage. Never commit it.
CHRONO_SIGNING_KEY_FILE="$EXTERNAL_SECRET_KEY" \
  python3 scripts/sign_package.py sign "$PAYLOAD_DIRECTORY" --version 1.38.1
python3 scripts/sign_package.py verify "$PAYLOAD_DIRECTORY" --version 1.38.1 \
  --public-key "$PINNED_PUBLIC_KEY"
```

```sh
python3 -m unittest discover -s scripts/tests -p test_package_signatures.py -v
# Real local payloads, disposable signing key only:
python3 scripts/test_signed_packages.py --apple "$GENERATED_SPM_PACKAGE" \
  --android "$LOCAL_MAVEN_REPOSITORY" --web "$NPM_TARBALL"
```


## Références

- [API Swift/SPM](../packages/apple/README.fr.md)
- [API AAR/Java Android](../packages/android/README.fr.md)
- [API Web/WASM et stockage chiffré](../packages/web/README.fr.md)
- [`PACKAGE-VALIDATION-20261029.json`](../provenance/PACKAGE-VALIDATION-20261029.json)
- [Critères de publication](RELEASE-GATES.fr.md)
- [`TOOLCHAIN-1.99.1-VALIDATION-20261029.json`](../provenance/TOOLCHAIN-1.99.1-VALIDATION-20261029.json)
- [`SDK-CONTINUATION-20261029.json`](../provenance/SDK-CONTINUATION-20261029.json)
- [Préparer la publication](../release/SETUP.fr.md)
- [Portée des validations](VALIDATION.fr.md)
