# Exemples d’apprentissage

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-12-23

Applications exécutables SwiftUI iOS, Java Android et Worker Web. Créez Alice/Bob, épinglez directement leurs clés, échangez KeyPackage/Welcome puis uniquement le ciphertext, déchiffrez, vérifiez la réponse chiffrée et le rejet de falsification. L’écran ne montre que des statuts fixes, aucun secret.

Les pairs partagent un processus ; état uniquement en mémoire. Chaque exécution crée une session neuve et les clics concurrents sont bloqués. Pas de relais réel, authentification, session persistée, Push, sélecteur de pièce jointe ou backup. Ajoutez la persistance atomique pour un produit. Sorties et clés debug jetables restent dans .cache ignoré, hors export/publication.

Le second bouton « Run security features » vérifie le numéro de sécurité et le QR, la clé d’appel issue de l’exporter, la mise à jour de clé (époque 1→2) un groupe de trois avec exclusion du membre retiré, le nettoyage des KeyPackages non utilisés (lister, supprimer ; un Welcome pour un paquet supprimé est refusé) et une enveloppe scellée (message MLS enveloppé pour la boîte de Grace, refusé pour une autre boîte, lisible après un Commit plus récent) ; chaque étape écrit une ligne fixe sans secret à l’écran et dans le journal de la plateforme.

L’exemple en ligne de commande `large_group` place 10 000 membres dans un groupe roster et vérifie l’adhésion, le déchiffrement et l’égalité des clés pour 20 membres choisis. Seul cet exemple relève les limites ; la bibliothèque et les paquets acceptent 1 000 membres.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

## Exemples et diagrammes communs (originaux)

```sh
cargo run --release --locked --manifest-path core/e2ee-mls/Cargo.toml \
  --features large-roster --example large_group
```


## Références

- [`README.ja.md`](README.ja.md)
- [Exemple iOS](ios/README.fr.md)
- [Exemple Android](android/README.fr.md)
- [Exemple Web](web/README.fr.md)
- [Utilisation et responsabilités](../docs/USAGE.fr.md)
- [API Web/WASM et stockage chiffré](../packages/web/README.fr.md)
