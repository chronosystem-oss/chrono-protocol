# 組み込みFAQ・問題解決

<!-- doc-languages:start -->
[English](TROUBLESHOOTING.md) | **日本語** | [Français](TROUBLESHOOTING.fr.md) | [Español](TROUBLESHOOTING.es.md) | [العربية](TROUBLESHOOTING.ar.md) | [简体中文](TROUBLESHOOTING.zh-Hans.md) | [繁體中文](TROUBLESHOOTING.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](TROUBLESHOOTING.md) · 2026-10-29

SPMのArtifacts欠落は生成ローカルpackage未準備です。x86_64 linkerエラーにはarm64 simulatorを使います。AARハッシュ不一致は停止し、同じ未信頼downloadから渡された値を期待値へ上書きしません。Webの/sdk/src/index.jsが読めなければpackage/子ディレクトリを指定し、window拒否は専用Workerへ移します。

空stateは削除指示ではありません。DB commit失敗時は送信・平文公開・ACKを行わず再評価します。IndexedDB消失／鍵喪失時は認証済み復旧・再登録が必要で、古いidentityへ無言で戻しません。Keychain/Keystoreは自動設定されません。10万履歴のbackup測定はMLS配送速度ではありません。失敗証跡を保持し、清掃は検証済み所有対象に限定します。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

## 関連資料

- [最初の暗号化会話](GETTING-STARTED.ja.md)
- [Web/WASM・暗号化DB API](../packages/web/README.ja.md)
- [パッケージと配布署名](PACKAGES.ja.md)
- [セキュリティ方針](../SECURITY.ja.md)
