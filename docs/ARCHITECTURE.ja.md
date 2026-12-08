# アーキテクチャと所有権

<!-- doc-languages:start -->
[English](ARCHITECTURE.md) | **日本語** | [Français](ARCHITECTURE.fr.md) | [Español](ARCHITECTURE.es.md) | [العربية](ARCHITECTURE.ar.md) | [简体中文](ARCHITECTURE.zh-Hans.md) | [繁體中文](ARCHITECTURE.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](ARCHITECTURE.md) · 2026-12-08

UIとowner別DB、認証済みrelay、端末の鍵保管は利用アプリ側です。Swift／Java／Web Worker連携層から共通Rustのprotocol・MLS・mediaを呼びます。薄いadapterに暗号ソースを複製しません。

ネイティブの割当安全性は、本人認証・認可・保存・鍵保管を代行しません。署名・binding・永続dedup・世代fenceを維持してください。上流パッチとソースハッシュを保持し、SafeTapが独立SDKへ差し替わったとは扱いません。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

## 共通の実行例・図（原文）

```mermaid
flowchart LR
 A[Application UI and owner-scoped DB] --> B[Swift / Java / Worker adapter]
 B --> C[Rust protocol / MLS / media]
 A --> D[Authenticated relay and transport]
 E[Platform key custody] --> B
 classDef app fill:#dbeafe,color:#111827
 classDef core fill:#dcfce7,color:#111827
 class A,B,D,E app
 class C core
```


## 関連資料

- [使い方と責任分担](USAGE.ja.md)
- [`SOURCE-MANIFEST.json`](../provenance/SOURCE-MANIFEST.json)
- [配置・公開境界](LAYOUT.ja.md)
