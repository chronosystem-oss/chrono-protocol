# 第三者依存と通知

<!-- doc-languages:start -->
[English](THIRD-PARTY.md) | **日本語** | [Français](THIRD-PARTY.fr.md) | [Español](THIRD-PARTY.es.md) | [العربية](THIRD-PARTY.ar.md) | [简体中文](THIRD-PARTY.zh-Hans.md) | [繁體中文](THIRD-PARTY.zh-Hant.md)

[文書一覧](docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](THIRD-PARTY.md) · 2026-10-29

OpenMLS provider・credential・storage、ed25519-dalek、curve25519-dalekのvendorライセンスとパッチ根拠を維持します。Cargo.lockの版だけで改変ソースを特定せずmanifestのハッシュを参照します。sodium 1.0.22は署名付きソースから別ビルドします。

旧Cargo inventoryは199項目の保守的集合で、Rust標準ライブラリ・compiler-builtins・NDK runtime・Web JS依存は別グラフです。Webはlibsodium-wrappers-sumo／libsodium-sumo0.8.4とISC原文を同梱し、runtime 1.0.22を検査します。全資料収集は正確な配布条件適用の承認ではありません。上流文書と法文は翻訳・上書きしません。

## 必須の契約・注意

英語LICENSEと上流の法文・著作権原文を保持します。翻訳は案内であり、依存をMITへ再ライセンスせず、法的義務やソース提供を省略しません。機械的な通知収集は適用条件の承認ではありません。

## 関連資料

- [`notice-inventory.json`](provenance/notice-inventory.json)
- [`manifest.json`](notices/runtime/manifest.json)
- [`MPL-2.0.txt`](notices/MPL-2.0.txt)
- [配布通知とソース提供](docs/DISTRIBUTION-NOTICES.ja.md)
- [検証範囲と未確認事項](docs/VALIDATION.ja.md)
- [パッケージと配布署名](docs/PACKAGES.ja.md)
