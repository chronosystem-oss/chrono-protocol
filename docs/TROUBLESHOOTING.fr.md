# Questions et dépannage

<!-- doc-languages:start -->
[English](TROUBLESHOOTING.md) | [日本語](TROUBLESHOOTING.ja.md) | **Français** | [Español](TROUBLESHOOTING.es.md) | [العربية](TROUBLESHOOTING.ar.md) | [简体中文](TROUBLESHOOTING.zh-Hans.md) | [繁體中文](TROUBLESHOOTING.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](TROUBLESHOOTING.md) · 2026-10-29

Artifacts SPM absent : préparez le paquet local généré. Erreur linker x86_64 : utilisez le simulateur arm64. Hachage AAR incorrect : arrêtez, ne remplacez pas la valeur attendue par celle du téléchargement non fiable. `/sdk/src/index.js` absent : sélectionnez package/. Rejet window : utilisez un Worker.

État vide ne signifie pas suppression. Commit DB échoué : ni envoi, ni clair UI, ni ACK ; réévaluez. Perte IndexedDB/clé : récupération authentifiée ou réenrôlement, jamais retour silencieux à une ancienne identité. Keychain/Keystore non automatiques.100k backups ne mesurent pas les livraisons MLS. Gardez les échecs et limitez le nettoyage aux objets possédés vérifiés.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

## Références

- [Première conversation chiffrée](GETTING-STARTED.fr.md)
- [API Web/WASM et stockage chiffré](../packages/web/README.fr.md)
- [Paquets et signatures](PACKAGES.fr.md)
- [Politique de sécurité](../SECURITY.fr.md)
