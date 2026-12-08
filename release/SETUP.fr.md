# Préparer la publication

<!-- doc-languages:start -->
[English](SETUP.md) | [日本語](SETUP.ja.md) | **Français** | [Español](SETUP.es.md) | [العربية](SETUP.ar.md) | [简体中文](SETUP.zh-Hans.md) | [繁體中文](SETUP.zh-Hant.md)

[Documentation](../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](SETUP.md) · 2026-12-08

Dépôt cible : `chronosystem-oss/chrono-protocol` ; nom npm : `@chronosystem-oss/chrono-protocol`. Créer le dépôt ne vérifie ni droits des mainteneurs, signalement privé, npm/OIDC, namespace Maven ni signatures réelles. La publication exige une décision explicite et distincte du propriétaire. Publier le code requiert les étapes 1–3, la partie source de l’étape 7 et l’étape 8 ; les étapes 4–6 ne concernent que les paquets. Canal de signalement : créez le dépôt privé, vérifiez son contenu, rendez-le public et activez aussitôt le signalement privé via l’API du dépôt (ou par défaut pour les nouveaux dépôts publics de l’organisation), vérifiez après publication le réglage et un signalement de test, puis seulement annoncez.

Créez un historique public neuf depuis l’export, jamais depuis Git privé. Configurez 2FA, mainteneurs de secours, clé publique épinglée, rotation/révocation. L’accusé sous 5 jours ouvrés est un objectif approuvé le 2026-12-08, pas un SLA. `prepare_release.py` génère une revue locale sans push, signature ni publication. Revérifiez manifeste SPM racine et sommes après signature réelle. Le commit de publication met à jour RELEASE-GATES et `release/targets.json`.

## Contrats et précautions

Préversion sans recommandation de production. Audit externe facultatif et non effectué ; revue interne, défauts, validation, licences et signalement privé restent requis. Publication source et distribution formelle sont séparées.

Vérifiez version attendue et liste exacte ; épinglez la clé publique par une voie indépendante de l’artefact. Checksum et identité signée sont distincts. Une signature jetable/ad-hoc n’est pas une signature officielle. Aucun secret, certificat ou token dans le code.

## Exemples et diagrammes communs (originaux)

```sh
python3 scripts/prepare_release.py --version 1.0.0-rc.1
```


## Références

- [Critères de publication](../docs/RELEASE-GATES.fr.md)
