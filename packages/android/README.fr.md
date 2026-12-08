# API AAR/Java Android

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-10-29

JNI/Java arm64-v8a, minSdk 26, Java 17 ; autres ABI et wrapper coroutine Kotlin absents. Gradle utilise ses plugins Java/Maven, l’AGP appartient à l’application. Il vérifie SHA256/ZIP/JNI/notices de l’AAR et assemble le classes.jar courant.

Coordonnée locale : `jp.co.chrono:chrono-protocol-android:1.0.0-rc.1`, non publiée sur Central. PGP vient des variables externes `CHRONO_MAVEN_SIGNING_KEY` et `CHRONO_MAVEN_SIGNING_PASSWORD`. Un test non signé exige le flag explicite ; absence de clé réelle fait échouer la signature. Appelez NativeBridge hors UI ; sidecar vide conserve l’état. Un AAR n’est pas signé comme un APK.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Gardez les entrées jusqu’au retour synchrone et libérez une seule fois le résultat complet d’origine, jamais ses enfants séparément. L’effacement intégral des copies Swift/JVM/JS/GC n’est pas garanti.

Vérifiez version attendue et liste exacte ; épinglez la clé publique par une voie indépendante de l’artefact. Checksum et identité signée sont distincts. Une signature jetable/ad-hoc n’est pas une signature officielle. Aucun secret, certificat ou token dans le code.

## Exemples et diagrammes communs (originaux)

```sh
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar=/absolute/path/to/verified-candidate.aar \
  -PchronoCandidateSHA256=EXPECTED_SHA256 \
  -PchronoUnsignedLocalCandidate=true
```

