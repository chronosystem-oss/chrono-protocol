# API Swift/SPM

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-12-12

Pour arm64 iOS 17+ et simulateur arm64 ; pas macOS, Intel ni URL publique. Utilisez le paquet généré par `prepare_apple_package.py`, pas un checkout supposé contenir les binaires ignorés.

L’actor `ChronoProtocol` sérialise le C ABI MLS et expose `evaluate(metadata:state:)` ainsi que la dérivation de clé d’archive. Les autres transformations média/archive passent par ChronoMedia natif ; toutes n’ont pas de wrapper haut niveau. Les requêtes suivent le JSON lié au contexte. État vide signifie aucun remplacement. Aucun Keychain, réseau ou rétablissement automatique.

La version est `1.38.1`. La préparation SwiftPM utilise le tag Git des sources `v1.38.1` ; Package.swift ne contient pas de champ de version du paquet. Les releases GitHub ne contiennent que les sources ; aucun paquet n'a été publié dans un registre.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Gardez les entrées jusqu’au retour synchrone et libérez une seule fois le résultat complet d’origine, jamais ses enfants séparément. L’effacement intégral des copies Swift/JVM/JS/GC n’est pas garanti.

Vérifiez version attendue et liste exacte ; épinglez la clé publique par une voie indépendante de l’artefact. Checksum et identité signée sont distincts. Une signature jetable/ad-hoc n’est pas une signature officielle. Aucun secret, certificat ou token dans le code.

Après un arrêt anormal, une transformation native peut laisser du clair dans `.st-e2ee-<32 hex minuscules>.partial`, dans le répertoire parent privé de destination. Le nom aléatoire reste interne au SDK : aucune correspondance individuelle avec le journal hôte n’est disponible. Pour nettoyer, exclure les nouvelles opérations et établir zéro opération active dans tout ce répertoire physique, pour tous les propriétaires, processus, extensions et workers ; conserver ce verrou jusqu’à la fin. Sinon différer. Ne pas parcourir les répertoires partagés ni supprimer par seul nom. Rapprocher séparément destinations finales et adoption DB avec le journal. Les IDs archive/roster sont opaques, jamais des chemins à concaténer. Les API Web Blob ne fournissent pas ce nettoyage natif. Supprimer uniquement le lien avec unlink : ne jamais écraser, tronquer ou utiliser shred, car un lien physique peut partager l’inode avec une destination déjà publiée. Vérifier un fichier ordinaire sans suivre les liens symboliques, utiliser unlinkat relatif au FD conservé du répertoire parent et ne jamais supprimer récursivement.

## Exemples et diagrammes communs (originaux)

```swift
import ChronoProtocol
let engine = ChronoProtocol()
let output = try await engine.evaluate(metadata: requestJSON, state: currentState)
```


## Références

- [Utilisation et responsabilités](../../docs/USAGE.fr.md)
