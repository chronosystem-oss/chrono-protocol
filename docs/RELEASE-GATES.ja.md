# 公開・製品利用の完了条件

<!-- doc-languages:start -->
[English](RELEASE-GATES.md) | **日本語** | [Français](RELEASE-GATES.fr.md) | [Español](RELEASE-GATES.es.md) | [العربية](RELEASE-GATES.ar.md) | [简体中文](RELEASE-GATES.zh-Hans.md) | [繁體中文](RELEASE-GATES.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](RELEASE-GATES.md) · 2026-12-21

ソースの公開、パッケージの配布、安定版・製品利用の推奨は別々に判断します。`prepare_release.py`は`release/targets.json`のフラグから、ソース公開に足りない条件とパッケージ配布に足りない条件を分けて出します。

ソースの公開に要るのは、repositoryの所有の確認、非公開の脆弱性報告の窓口（公開と同時に有効にし、公知の前に試しの報告で確認）、対応方針の承認、ソースの範囲のライセンス確認、オーナーの公開の判断です。自社のコードはMITで、依存はMIT・Apache-2.0・BSD・ISC・MPL-2.0（hpke-rs、無改変）・aws-lcで、GPLだけのものはありません。パッケージの配布には、さらにnpm・Maven Centralの名前の確認、Apple・Maven PGPの正式な署名ID、独立した成果物の鍵、同梱するネイティブランタイムの配布ライセンスの確認が要ります。iOS 17の実行などの技術的な受け入れは別に残っています。CIは手元だけで流します（GitHub Actionsは使いません）。オーナーは2026-12-08に、repositoryの所有の確認、対応方針、ソースの範囲のライセンス確認、公開を承認しました。repositoryは非公開で作って確かめてから公開します。報告の窓口の確認とパッケージの配布は未了です。ソースは既存のGit履歴なしで抽出します。外部の専門監査は任意で未実施であり、内部レビューを免除しません。

## 必須の契約・注意

プレリリースで製品利用推奨は未実施です。外部監査は任意・未実施で、内部レビュー・既知不具合修正・技術検証・依存ライセンス義務・非公開報告窓口は必要です。ソース公開と正式配布を別判定にします。

## 関連資料

- [公開準備の手順](../release/SETUP.ja.md)
- [パッケージと配布署名](PACKAGES.ja.md)
- [配布通知とソース提供](DISTRIBUTION-NOTICES.ja.md)
- [検証範囲と未確認事項](VALIDATION.ja.md)
- [リリースレビュー方針](RELEASE-REVIEW-POLICY.ja.md)
- [ベンチマークと測定範囲](BENCHMARKS.ja.md)
- [配置・公開境界](LAYOUT.ja.md)
