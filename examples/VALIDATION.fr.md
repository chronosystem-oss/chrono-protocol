# Validation des exemples

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | **Français** | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | [繁體中文](VALIDATION.zh-Hant.md)

[Documentation](../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](VALIDATION.md) · 2026-10-29

Le 2026-10-29 :1 test UI réussi sans échec sur simulateur iOS 26.5 arm64 ; Android API 36 dédié consommant le vrai AAR, signature APK/alignement 16KiB et deux clics ; Chromium, deux clics. Huit tests d’export ont réussi. Aucun téléphone réel, compte, relais, déploiement ou push.

Corrections : helper Java doublé, demande x86_64, mauvais dossier Web, chevauchement des barres Android, succès périmé au second test, taille de lancement iOS et recherche d’app absente. Les échecs bruts restent privés ; SHA256 des logs finaux dans la référence anglaise. Traduire ne crée pas de nouvelle certification physique/crypto/performance.

2026-11-07 : ajout du bouton numéro de sécurité/clé d’appel/mise à jour de clé/groupe de trois. Web et iOS (simulateur iOS 26.5 dédié, 2 tests UI sans échec, lignes vérifiées dans le journal) réussis. Android : build et signature APK réussis, puis, sur un émulateur API 31 dédié, chaque bouton pressé deux fois et lignes vérifiées dans logcat : réussi. Les nouveaux émulateurs API 36.1/37 se bloquaient d’abord au démarrage à cause de la connexion au netsim partagé ; sans UWB ni flux de paquets WiFi ils démarrent, et la vérification a aussi réussi sur API 36 et API 37. Le 2026-11-08, une cinquième étape « KeyPackages non utilisés » (lister, supprimer ; un Welcome pour un paquet supprimé est refusé) a été ajoutée aux trois exemples et vérifiée sur Web, iOS (simulateur iOS 26.5 dédié) et Android (émulateur API 36.1 dédié). Le même jour, une sixième étape « Enveloppe scellée » (masquage de l’expéditeur) a été ajoutée et vérifiée sur Web, iOS (simulateur iOS 26.5 dédié) et Android (émulateur API 36.1 dédié). Le même jour, la signature de la clé d’enveloppe couvre aussi la boîte aux lettres et la clé d’accès (`f7fee8c`) et l’étape 6 a été adaptée ; le Web a réussi. Le 2026-11-11, les trois exemples ont été réexécutés avec un SDK de même code que HEAD (`5b32289`) : iOS (simulateur iOS 26.5 dédié, 2 tests UI, 0 échec) et Android (émulateur API 36.1 dédié, `check.py` réussi ; les essais 2 et 3 ont échoué dans `uiautomator` avant toute cryptographie) ont réussi, ce qui comble le manque. Pour le Web, la construction wasm échouait à HEAD (changement des époques passées `9ce203b`, E0308) ; après le correctif `7fbe152`, `check.mjs` et les tests de `packages/web` ont réussi.

## Contrats et précautions

Les résultats valent pour les entrées/versions/outils/conditions enregistrés. Réutilisez une preuve identique ; retestez le minimum affecté par changement, échec ou manque. Ne remplacez pas les échecs par des succès ; une modification de texte ne justifie pas de nouveaux essais crypto/appareil/performance.
