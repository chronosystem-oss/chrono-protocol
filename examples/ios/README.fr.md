# Exemple iOS

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-10-29

Il faut Apple Silicon, Xcode complet, XcodeGen et un SPM local généré avec XCFrameworks vérifiés. Ajustez le chemin du paquet dans project.yml puis générez le projet. Aucune URL publique SPM n’est présumée. Arm64 seul, cible minimale iOS 17 sans garantie de toutes versions.

Sur un simulateur dédié, appuyez sur Run encrypted conversation : message, réponse et falsification rejetée. DemoUITests appuie deux fois, vérifie des sessions neuves et conserve une capture. Aucune identité d’entreprise/team embarquée ; signature de simulateur uniquement.

## Exemples et diagrammes communs (originaux)

```sh
cd examples/ios
xcodegen generate
xcodebuild -project ChronoProtocolDemo.xcodeproj -scheme ChronoProtocolDemo \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath ../../.cache/examples-ios CODE_SIGNING_ALLOWED=NO build
open ChronoProtocolDemo.xcodeproj
```


## Références

- [Paquets et signatures](../../docs/PACKAGES.fr.md)
