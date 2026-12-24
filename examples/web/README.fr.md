# Exemple Web

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-10-29

Node 22+ et paquet Web construit localement requis. Passez à serve.mjs le sous-dossier package/ contenant src/, wasm/, node_modules/, pas son parent. Ouvrez localhost dans Chromium et cliquez. Ni publication npm, CDN ni compte relais.

Un Worker court est créé à chaque fois ; vérification du chiffrement/réponse et rejet de falsification/replay/mauvais routage. Aucun clair ni état privé n’est envoyé à la page. Des requêtes HTTP d’assets locaux existent. Serveur loopback de développement ; production avec bundler/HTTPS. check.mjs clique deux fois.

La revue ciblée finale a corrigé les échanges de manifeste lors des signatures, les fichiers locaux dans les paquets, les erreurs de lecture et le retour de page Web, ainsi que les frontières d’entrée/nettoyage Android. Les régressions ciblées ont été vérifiées ; cryptographie et performances physiques inchangées n’ont pas été répétées. Les paquets contiennent sept README ; les liens croisés visent le tag source de la même version et fonctionnent une fois ce tag poussé.

## Exemples et diagrammes communs (originaux)

```sh
node examples/web/serve.mjs /path/to/verified-web-package
# Open http://127.0.0.1:8787 in Chromium
```


## Références

- [`build_web_package.py`](../../scripts/build_web_package.py)
