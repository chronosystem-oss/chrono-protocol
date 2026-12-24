# Androidサンプルの起動

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](../../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](README.md) · 2026-10-29

JDK 17+・Python 3.9+・Android 36／build-tools36.1.0とAPI26+ arm64 emulatorを使います。別経路で署名確認したAARと期待SHA256をbuild.pyへ渡します。builderは入力境界・通知を検証し、2日間の使い捨てdebug署名と16KiB整列を確認します。インストール／公開はしません。

明示serialの専用emulatorへ手動導入し、ボタンで会話を実行します。ネットワーク権限はありません。check.pyは実機と既存sampleデータを拒否し、新規インストール・2回操作・自分のアプリ清掃だけを行います。

最終の限定点検で、署名の差し替え競合、梱包へのローカル設定混入、Webの保存読込失敗／画面復帰、Android試験の入力・清掃境界を修正しました。変更箇所を再現・回帰検証し、未変更の暗号・実機性能試験は再実行していません。配布用READMEは7ロケールを含め、文書横断リンクは同じ版のソースタグを参照し、そのタグがpushされた後に開けます。

## 共通の実行例・図（原文）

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


## 関連資料

- [パッケージと配布署名](../../docs/PACKAGES.ja.md)
