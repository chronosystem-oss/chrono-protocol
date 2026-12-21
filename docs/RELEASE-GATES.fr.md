# Critères de publication

<!-- doc-languages:start -->
[English](RELEASE-GATES.md) | [日本語](RELEASE-GATES.ja.md) | **Français** | [Español](RELEASE-GATES.es.md) | [العربية](RELEASE-GATES.ar.md) | [简体中文](RELEASE-GATES.zh-Hans.md) | [繁體中文](RELEASE-GATES.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](RELEASE-GATES.md) · 2026-12-21

Publication du code source, distribution des paquets et recommandation d’une version stable sont trois décisions distinctes. `prepare_release.py` liste séparément, à partir des indicateurs de `release/targets.json`, ce qui manque pour publier le code et pour distribuer les paquets.

Publier le code exige : propriété du dépôt vérifiée, signalement privé des vulnérabilités (activé avec la publication, vérifié par un test avant l’annonce), politique de réponse approuvée, revue des licences du code source et décision explicite du propriétaire. Le code propre est sous MIT ; les dépendances sont sous MIT, Apache-2.0, BSD, ISC, MPL-2.0 (hpke-rs, non modifié) et aws-lc, aucune uniquement sous GPL. Distribuer les paquets exige en plus : espaces de noms npm et Maven Central, identités de signature Apple et PGP Maven, clé d’artefact indépendante et revue des licences des runtimes natifs inclus. L’acceptation technique (exécution iOS 17) reste distincte. La CI s’exécute uniquement en local (GitHub Actions n’est pas utilisé). Le 2026-12-08, le propriétaire a validé la propriété du dépôt, la politique de réponse, la revue des licences du code et la publication ; le dépôt est créé privé, vérifié, puis rendu public. La vérification du canal de signalement et la distribution des paquets restent à faire. Exportez sans l’historique Git existant. L’audit externe est facultatif et non effectué ; il ne dispense pas de revue interne.

## Contrats et précautions

Préversion sans recommandation de production. Audit externe facultatif et non effectué ; revue interne, défauts, validation, licences et signalement privé restent requis. Publication source et distribution formelle sont séparées.

## Références

- [Préparer la publication](../release/SETUP.fr.md)
- [Paquets et signatures](PACKAGES.fr.md)
- [Notices et offre de sources](DISTRIBUTION-NOTICES.fr.md)
- [Portée des validations](VALIDATION.fr.md)
- [Politique de revue](RELEASE-REVIEW-POLICY.fr.md)
- [Mesures et limites](BENCHMARKS.fr.md)
- [Organisation et publication](LAYOUT.fr.md)
