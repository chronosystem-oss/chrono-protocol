# iOSサンプルの起動

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](../../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](README.md) · 2026-10-29

Apple Silicon・full Xcode・XcodeGenと検証済みXCFrameworkを含む生成SPMが必要です。project.ymlのpackage pathを用意したローカルSPMへ合わせ、XcodeGenでprojectを生成します。公開SPM URLを仮定しません。arm64専用でiOS17を最低設定にしていますが、全OS実行保証ではありません。

専用simulatorでRun encrypted conversationを押すと暗号会話・返信・改ざん拒否を確認します。DemoUITestsはボタンを2回押し、新規sessionと画面を確認してscreenshotを残します。会社署名や開発teamは埋め込まず、simulator signingのみです。

## 共通の実行例・図（原文）

```sh
cd examples/ios
xcodegen generate
xcodebuild -project ChronoProtocolDemo.xcodeproj -scheme ChronoProtocolDemo \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath ../../.cache/examples-ios CODE_SIGNING_ALLOWED=NO build
open ChronoProtocolDemo.xcodeproj
```


## 関連資料

- [パッケージと配布署名](../../docs/PACKAGES.ja.md)
