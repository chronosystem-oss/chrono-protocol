# サンプル検証記録

<!-- doc-languages:start -->
[English](VALIDATION.md) | **日本語** | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | [繁體中文](VALIDATION.zh-Hant.md)

[文書一覧](../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](VALIDATION.md) · 2026-10-29

2026-10-29にiOS26.5 arm64 simulatorのUI試験1件・失敗0、Android API 36専用emulatorの実AAR消費・APK署名／16KiB整列・画面操作2回、Chromiumの画面操作2回が成功しました。公開抽出の8試験も成功しました。実機・実アカウント・relay・配備・pushは使っていません。

初回のJava helper重複、x86_64要求、Web package親指定、Android system bar重なり、古い成功表示での再試験誤判定、iOS launch-size切れ、未インストール照会の失敗を修正しました。失敗原記録は非公開、最終log SHA256は英語記録に保持しています。文書翻訳は新たな実機・暗号・性能認定ではありません。

2026-11-07：安全番号・通話の鍵・鍵の更新・3人グループのボタンを追加しました。WebとiOS（iOS 26.5専用simulator、UI試験2件・失敗0、OSログで手順の行を確認）は成功しました。AndroidはビルドとAPK署名に加え、API 31の専用emulatorで両方のボタンを2回ずつ押し、logcatで手順の行を確認して成功しました。新しく作ったAPI36.1／37のemulatorは最初は起動中に止まりましたが、原因は共有のnetsimへの接続で、UWBとWiFiのパケット転送を止めると起動し、API 36とAPI37でも成功しました。2026-11-08に5つ目の機能「使われなかったKeyPackage」（一覧・削除、消したものへのWelcomeは拒否）を3つのexampleに足し、Web・iOS（専用iOS26.5シミュレーター、UI試験2件）・Android（専用API36.1 emulator）で成功しました。同日、6つ目の機能「封筒（送信者の秘匿）」を3つのexampleに足し、Web・iOS（専用iOS26.5シミュレーター）・Android（専用API36.1 emulator）で成功しました。同日、封筒の鍵の署名に受け箱とアクセス鍵を含めるように変え（`f7fee8c`）、手順6を合わせました。Webでは成功しました。2026-11-11：HEAD（`5b32289`）と同じコードのSDKで3つを再実行し、iOS（専用iOS26.5シミュレーター、UI試験2件・失敗0、手順の行12）とAndroid（専用API36.1 emulator、`check.py`成功、手順の行12。2・3回目は起動直後の`uiautomator`の失敗で、暗号の前に止まった）で成功し、未実行を解消しました。WebはHEADでwasmの組み立てが失敗したため（`9ce203b`の過去のepochの変更、E0308）、直し（`7fbe152`）の後に作り直して`check.mjs`と`packages/web`の試験が成功しました。

## 必須の契約・注意

結果は記録された入力・版・ツール・環境の範囲に限ります。同一条件の成功証跡は再利用し、変更・失敗・未確認事項に関係する最小範囲を再試験します。元の失敗を成功へ書き換えず、文書変更だけで暗号／実機／性能を再測定しません。
