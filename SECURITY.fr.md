# Politique de sécurité

<!-- doc-languages:start -->
[English](SECURITY.md) | [日本語](SECURITY.ja.md) | **Français** | [Español](SECURITY.es.md) | [العربية](SECURITY.ar.md) | [简体中文](SECURITY.zh-Hans.md) | [繁體中文](SECURITY.zh-Hant.md)

[Documentation](docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](SECURITY.md) · 2026-12-08

Aucune version n’est supportée en production. L’audit externe est facultatif et non effectué ; revue interne, correction et validation restent nécessaires. Signalez les vulnérabilités en privé via le signalement privé de GitHub (onglet Security, « Report a vulnerability »). Le canal est activé dès que le dépôt devient public et vérifié par un signalement de test avant l’annonce ; la politique de réponse a été approuvée le 2026-12-08. N’exposez ni clés réelles, texte clair, données personnelles ni détails d’exploitation dans les issues.

BrowserVault authentifie les lignes et contrôle génération/CAS, pas l’appelant. Dérivez owner d’une admission authentifiée, jamais d’une URL. Une CryptoKey non extractible n’est pas une isolation matérielle contre XSS, code du même origin ou vol du profil complet. Clé externe, déverrouillage/récupération et ancre indépendante anti-rollback restent distincts. Invalidez handles et réponses UI retardées au changement de compte.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Préversion sans recommandation de production. Audit externe facultatif et non effectué ; revue interne, défauts, validation, licences et signalement privé restent requis. Publication source et distribution formelle sont séparées.

## Références

- [Politique de revue](docs/RELEASE-REVIEW-POLICY.fr.md)
- [Préparer la publication](release/SETUP.fr.md)
