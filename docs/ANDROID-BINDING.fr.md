# Contrats JNI Android

<!-- doc-languages:start -->
[English](ANDROID-BINDING.md) | [日本語](ANDROID-BINDING.ja.md) | **Français** | [Español](ANDROID-BINDING.es.md) | [العربية](ANDROID-BINDING.ar.md) | [简体中文](ANDROID-BINDING.zh-Hans.md) | [繁體中文](ANDROID-BINDING.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](ANDROID-BINDING.md) · 2026-10-29

Adaptateur borné arm64-v8a/API 26, bytecode Java 17. Limites : metadata 128MiB, état 32MiB, clé archive 32B, clé fichier 32B/contexte 65B/digest 32B, entrée history06 de 256KiB. Annulation par polling synchrone AtomicBoolean ; null la désactive. Les copies JNI sont effacées, pas toutes celles de la JVM/GC.

Seul l’ancêtre fixe de l’alias Android `/data/user/<current-user>` est résolu ; les suffixes non fiables restent contrôlés par FD/no-follow. FIFO : ouverture non bloquante puis fichier régulier exigé. Le manifeste épingle les deux .so et leurs SHA256 ; ELF LOAD alignés 16KiB. Installez seulement un nouvel APK et nettoyez ses objets exacts après succès.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Gardez les entrées jusqu’au retour synchrone et libérez une seule fois le résultat complet d’origine, jamais ses enfants séparément. L’effacement intégral des copies Swift/JVM/JS/GC n’est pas garanti.

Après un arrêt anormal, une transformation native peut laisser du clair dans `.st-e2ee-<32 hex minuscules>.partial`, dans le répertoire parent privé de destination. Le nom aléatoire reste interne au SDK : aucune correspondance individuelle avec le journal hôte n’est disponible. Pour nettoyer, exclure les nouvelles opérations et établir zéro opération active dans tout ce répertoire physique, pour tous les propriétaires, processus, extensions et workers ; conserver ce verrou jusqu’à la fin. Sinon différer. Ne pas parcourir les répertoires partagés ni supprimer par seul nom. Rapprocher séparément destinations finales et adoption DB avec le journal. Les IDs archive/roster sont opaques, jamais des chemins à concaténer. Les API Web Blob ne fournissent pas ce nettoyage natif. Supprimer uniquement le lien avec unlink : ne jamais écraser, tronquer ou utiliser shred, car un lien physique peut partager l’inode avec une destination déjà publiée. Vérifier un fichier ordinaire sans suivre les liens symboliques, utiliser unlinkat relatif au FD conservé du répertoire parent et ne jamais supprimer récursivement.

## Exemples et diagrammes communs (originaux)

```mermaid
flowchart LR
    A[Native executable tests] --> B[Shell-owned private paths]
    B --> C[App sandbox unverified]
    classDef known fill:#d7f0de,color:#102a15
    classDef gap fill:#ffe1d5,color:#512512
    class A,B known
    class C gap
```

```mermaid
flowchart LR
    A[Hash-pinned two native libraries] --> B[Private AAR]
    B --> C[Fresh test-only APK consumes AAR]
    C --> D[Actual ART / JNI / app-private storage]
    D --> E[Result and exact-owned cleanup receipt]
    classDef measured fill:#d7f0de,color:#102a15
    class A,B,C,D,E measured
```


## Références

- [Paquets et signatures](PACKAGES.fr.md)
- [Utilisation et responsabilités](USAGE.fr.md)
