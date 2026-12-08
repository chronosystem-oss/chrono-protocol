# Architecture et propriété

<!-- doc-languages:start -->
[English](ARCHITECTURE.md) | [日本語](ARCHITECTURE.ja.md) | **Français** | [Español](ARCHITECTURE.es.md) | [العربية](ARCHITECTURE.ar.md) | [简体中文](ARCHITECTURE.zh-Hans.md) | [繁體中文](ARCHITECTURE.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](ARCHITECTURE.md) · 2026-12-08

L’application possède UI, base par propriétaire, relais authentifié et garde des clés. Les adaptateurs Swift/Java/Worker appellent protocol/MLS/media Rust communs sans dupliquer les sources cryptographiques.

La sûreté des allocations natives ne remplace ni authentification, autorisation, stockage ni garde des clés. Préservez signatures, contexte lié, déduplication durable et barrières de génération. Conservez patches et hachages ; ces composants autonomes ne signifient pas que SafeTap les a adoptés.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

## Exemples et diagrammes communs (originaux)

```mermaid
flowchart LR
 A[Application UI and owner-scoped DB] --> B[Swift / Java / Worker adapter]
 B --> C[Rust protocol / MLS / media]
 A --> D[Authenticated relay and transport]
 E[Platform key custody] --> B
 classDef app fill:#dbeafe,color:#111827
 classDef core fill:#dcfce7,color:#111827
 class A,B,D,E app
 class C core
```


## Références

- [Utilisation et responsabilités](USAGE.fr.md)
- [`SOURCE-MANIFEST.json`](../provenance/SOURCE-MANIFEST.json)
- [Organisation et publication](LAYOUT.fr.md)
