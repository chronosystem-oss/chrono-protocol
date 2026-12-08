# Android AAR/Java API

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](../../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](README.md) · 2026-10-29

arm64-v8a・minSdk 26・Java 17のJNI/Javaです。他ABIやKotlin coroutine wrapperは未提供です。GradleはJava/Maven標準pluginを使い、AGPは利用アプリ側です。入力AARのSHA256・ZIP安全性・JNI・通知を検査し、最新classes.jarと組み立てます。

ローカル座標は`jp.co.chrono:chrono-protocol-android:1.0.0-rc.1`、Maven Central未公開です。署名鍵は外部変数`CHRONO_MAVEN_SIGNING_KEY`と`CHRONO_MAVEN_SIGNING_PASSWORD`から供給します。ローカル未署名には明示flagが必要で、正式鍵欠落は失敗します。NativeBridgeはUI外で呼び、空sidecarは既存stateを維持します。AARはAPK署名対象ではありません。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

同期呼出しが返るまで入力bufferを保持し、返却元の完全なresultを一度だけ解放します。子bufferを別途freeしません。Swift・JVM・JS・GC管理コピーの完全消去は保証できません。

期待バージョンと正確なファイル一覧を照合し、公開鍵は成果物と独立した信頼経路で固定します。checksumと配布者署名は別です。使い捨て／ad-hoc署名を正式署名と呼びません。秘密鍵・証明書・tokenはソースへ入れません。

## 共通の実行例・図（原文）

```sh
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar=/absolute/path/to/verified-candidate.aar \
  -PchronoCandidateSHA256=EXPECTED_SHA256 \
  -PchronoUnsignedLocalCandidate=true
```

