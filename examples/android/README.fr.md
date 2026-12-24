# Exemple Android

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-10-29

Utilisez JDK 17+, Python 3.9+, Android 36/build-tools36.1.0 et émulateur arm64 API 26+. Donnez à build.py un AAR dont la signature a été vérifiée indépendamment et son SHA256 attendu. Il contrôle frontières/notices, signe avec une identité debug jetable de 2 jours et vérifie l’alignement 16KiB. Il n’installe ni ne publie.

Installez explicitement sur l’émulateur dédié puis appuyez sur le bouton. Aucune permission réseau. check.py refuse téléphone réel et données préexistantes, installe neuf, appuie deux fois et retire uniquement son application.

La revue ciblée finale a corrigé les échanges de manifeste lors des signatures, les fichiers locaux dans les paquets, les erreurs de lecture et le retour de page Web, ainsi que les frontières d’entrée/nettoyage Android. Les régressions ciblées ont été vérifiées ; cryptographie et performances physiques inchangées n’ont pas été répétées. Les paquets contiennent sept README ; les liens croisés visent le tag source de la même version et fonctionnent une fois ce tag poussé.

## Exemples et diagrammes communs (originaux)

```sh
export JAVA_HOME=/path/to/jdk
export ANDROID_HOME=/path/to/android-sdk
python3 examples/android/build.py --aar /path/to/verified-sdk.aar --sha256 VERIFIED_SHA256
# Only when ready to use a dedicated emulator; substitute its serial and printed APK:
adb -s EMULATOR_SERIAL install -t /path/to/example.apk
adb -s EMULATOR_SERIAL shell am start -n jp.co.chrono.examples.protocol/jp.co.chrono.examples.DemoActivity
# After inspection, remove only this example:
adb -s EMULATOR_SERIAL uninstall jp.co.chrono.examples.protocol
```

```sh
python3 examples/android/check.py --serial EMULATOR_SERIAL --apk /path/to/example.apk
```


## Références

- [Paquets et signatures](../../docs/PACKAGES.fr.md)
