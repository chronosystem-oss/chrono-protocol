# 公開準備の手順

<!-- doc-languages:start -->
[English](SETUP.md) | **日本語** | [Français](SETUP.fr.md) | [Español](SETUP.es.md) | [العربية](SETUP.ar.md) | [简体中文](SETUP.zh-Hans.md) | [繁體中文](SETUP.zh-Hant.md)

[文書一覧](../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](SETUP.md) · 2026-12-08

対象のrepositoryは`chronosystem-oss/chrono-protocol`、npm名は`@chronosystem-oss/chrono-protocol`です。repositoryの作成は、保守者の権限・非公開脆弱性報告・npm/OIDC・Maven namespace・正式署名IDの確認を意味しません。公開にはオーナーの別の明示的な判断が要ります。ソースの公開に要るのは手順1〜3・7のソース部分・8で、手順4〜6はパッケージの配布だけに要ります。脆弱性報告の窓口は、repoを非公開で作って中身を確かめ、公開に切り替えた直後にrepoのAPIで有効にします（organizationで新しい公開repoに既定で有効にしてもよい）。公開後に設定と試しの報告で確かめ、そのあとで公知します。

私有Git履歴ではなく抽出済みソースから新規公開履歴を作ります。2FA・バックアップ保守者・公開鍵固定・鍵更新／失効を整備し、5営業日以内の受領連絡は2026-12-08に承認した目標で、SLAではありません。`prepare_release.py`はローカル確認物だけを生成し、push・署名・公開しません。SPM root定義と実チェックサムを確認し、正式署名後に再生成します。公開のcommitでRELEASE-GATESと`release/targets.json`の状態を更新します。

## 必須の契約・注意

プレリリースで製品利用推奨は未実施です。外部監査は任意・未実施で、内部レビュー・既知不具合修正・技術検証・依存ライセンス義務・非公開報告窓口は必要です。ソース公開と正式配布を別判定にします。

期待バージョンと正確なファイル一覧を照合し、公開鍵は成果物と独立した信頼経路で固定します。checksumと配布者署名は別です。使い捨て／ad-hoc署名を正式署名と呼びません。秘密鍵・証明書・tokenはソースへ入れません。

## 共通の実行例・図（原文）

```sh
python3 scripts/prepare_release.py --version 1.0.0-rc.1
```


## 関連資料

- [公開・製品利用の完了条件](../docs/RELEASE-GATES.ja.md)
