# 最初の暗号化会話

<!-- doc-languages:start -->
[English](GETTING-STARTED.md) | **日本語** | [Français](GETTING-STARTED.fr.md) | [Español](GETTING-STARTED.es.md) | [العربية](GETTING-STARTED.ar.md) | [简体中文](GETTING-STARTED.zh-Hans.md) | [繁體中文](GETTING-STARTED.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](GETTING-STARTED.md) · 2026-10-29

まずexamplesのiOS・Android・Webから1つ選び、検証済みローカルSDKを用意します。iOSはApple Silicon／Xcode／XcodeGen、AndroidはJDK17+／Python 3.9+／Android SDK、WebはNode22+／生成WASMを使います。実アカウント・relay・公開操作は不要です。

新しい2者の公開鍵を直接固定し、KeyPackage→Welcome→暗号文の受渡し→復号→返信→改ざん拒否と進みます。メモリー内sampleのstate採用を製品へそのまま転用せず、製品ではDB/outbox/historyの原子保存を実装します。HTTP/WSS・認可・鍵管理・復旧・保持・通知privacyは利用側です。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

## 共通の実行例・図（原文）

```mermaid
sequenceDiagram
 participant A as Alice (local)
 participant B as Bob (local)
 A->>B: Directly verify public identity pins
 B->>A: Public KeyPackage
 A->>B: Welcome
 A->>A: Prepare next state and encrypted message
 A->>B: Copy ciphertext only (in-memory relay)
 B->>B: Verify binding, decrypt, adopt ephemeral state
 B->>A: Encrypted reply
 A->>A: Verify reply; reject altered ciphertext
```


## 関連資料

- [iOSサンプルの起動](../examples/ios/README.ja.md)
- [Androidサンプルの起動](../examples/android/README.ja.md)
- [Webサンプルの起動](../examples/web/README.ja.md)
- [使い方と責任分担](USAGE.ja.md)
- [パッケージと配布署名](PACKAGES.ja.md)
- [セキュリティ方針](../SECURITY.ja.md)
- [ライセンス適用範囲](../LICENSE-SCOPE.ja.md)
- [検証範囲と未確認事項](VALIDATION.ja.md)
- [公開・製品利用の完了条件](RELEASE-GATES.ja.md)
