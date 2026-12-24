# Swift/SPM API

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](../../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](README.md) · 2026-12-12

arm64 iOS 17+／arm64シミュレーター用です。macOS・Intel simulator・公開URLは未対応です。`prepare_apple_package.py`の生成したパッケージを使い、ソースだけに無視対象Artifactsがあると仮定しません。

`ChronoProtocol` actorは共通MLS C ABIを直列実行し、`evaluate(metadata:state:)`とarchive key導出を公開します。media／archiveの全高水準ラッパーは未実装で、native ChronoMediaを使います。要求はbinding付きJSON契約です。空stateは置換なし。Keychain設定・通信・復旧を自動実施しません。

版は`1.38.1`です。SPMのリリース準備ではソースのGitタグ`v1.38.1`を使用します。Package.swiftにパッケージ版フィールドはありません。GitHubのreleaseはソースだけで、レジストリへのパッケージの公開はしていません。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

同期呼出しが返るまで入力bufferを保持し、返却元の完全なresultを一度だけ解放します。子bufferを別途freeしません。Swift・JVM・JS・GC管理コピーの完全消去は保証できません。

期待バージョンと正確なファイル一覧を照合し、公開鍵は成果物と独立した信頼経路で固定します。checksumと配布者署名は別です。使い捨て／ad-hoc署名を正式署名と呼びません。秘密鍵・証明書・tokenはソースへ入れません。

nativeファイル変換が異常終了すると、出力先のprivate親ディレクトリに、暗号化時は暗号文、復号時は平文を含む`.st-e2ee-<32桁小文字hex>.partial`が残る場合があります。stage名はSDK内部の乱数で、ホストには返されず、journal行との個別照合はできません。清掃時は、その物理ディレクトリを使う全owner・プロセス・拡張・workerが守る排他を取得し、新規操作を止め、進行中操作が0と確認できる間だけ孤児stageを清掃します。確認できなければ延期します。共有場所や名前一致だけでは削除しません。最終出力とDB採用のjournal照合は別に行います。archive/roster IDはopaque識別子で、パスへ直接連結しません。Web Blob APIにnative清掃APIはありません。清掃はunlinkのみとし、上書き・切り詰め・shredは禁止です。stageがhard linkによって公開済み出力と同じinodeを共有する場合があるためです。symlinkを追跡せず通常ファイルであることを確認し、保持中の親ディレクトリFD基準のunlinkatを用い、再帰削除しません。

## 共通の実行例・図（原文）

```swift
import ChronoProtocol
let engine = ChronoProtocol()
let output = try await engine.evaluate(metadata: requestJSON, state: currentState)
```


## 関連資料

- [使い方と責任分担](../../docs/USAGE.ja.md)
