# Android JNI契約

<!-- doc-languages:start -->
[English](ANDROID-BINDING.md) | **日本語** | [Français](ANDROID-BINDING.fr.md) | [Español](ANDROID-BINDING.es.md) | [العربية](ANDROID-BINDING.ar.md) | [简体中文](ANDROID-BINDING.zh-Hans.md) | [繁體中文](ANDROID-BINDING.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](ANDROID-BINDING.md) · 2026-10-29

arm64-v8a・API 26下限・Java 17 bytecodeの限定adapterです。metadata 128MiB／state 32MiB、archive key 32B、file key 32B／binding 65B／digest 32B、history06入力256KiB。AtomicBooleanを同期pollして取消し、nullは取消なしです。JNI一時コピーは消去しますがJVM/GCコピーは保証できません。

Android自身の`/data/user/<current-user>`別名は固定ancestorのみ解決し、未信頼suffixはFD基準のno-followで検査します。FIFOは非blocking open後にregular file検証します。manifestは2つの.soの正確なSHA256とarm64-v8aを固定し、ELF LOADは16KiB整列です。新規APKだけを導入し、成功時に正確な所有対象だけ清掃します。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

同期呼出しが返るまで入力bufferを保持し、返却元の完全なresultを一度だけ解放します。子bufferを別途freeしません。Swift・JVM・JS・GC管理コピーの完全消去は保証できません。

nativeファイル変換が異常終了すると、出力先のprivate親ディレクトリに、暗号化時は暗号文、復号時は平文を含む`.st-e2ee-<32桁小文字hex>.partial`が残る場合があります。stage名はSDK内部の乱数で、ホストには返されず、journal行との個別照合はできません。清掃時は、その物理ディレクトリを使う全owner・プロセス・拡張・workerが守る排他を取得し、新規操作を止め、進行中操作が0と確認できる間だけ孤児stageを清掃します。確認できなければ延期します。共有場所や名前一致だけでは削除しません。最終出力とDB採用のjournal照合は別に行います。archive/roster IDはopaque識別子で、パスへ直接連結しません。Web Blob APIにnative清掃APIはありません。清掃はunlinkのみとし、上書き・切り詰め・shredは禁止です。stageがhard linkによって公開済み出力と同じinodeを共有する場合があるためです。symlinkを追跡せず通常ファイルであることを確認し、保持中の親ディレクトリFD基準のunlinkatを用い、再帰削除しません。

## 共通の実行例・図（原文）

```mermaid
flowchart LR
    A[Native executable tests] --> B[Shell-owned private paths]
    B --> C[App sandbox unverified]
    classDef known fill:#d7f0de,color:#102a15
    classDef gap fill:#ffe1d5,color:#512512
    class A,B known
    class C gap
```

```mermaid
flowchart LR
    A[Hash-pinned two native libraries] --> B[Private AAR]
    B --> C[Fresh test-only APK consumes AAR]
    C --> D[Actual ART / JNI / app-private storage]
    D --> E[Result and exact-owned cleanup receipt]
    classDef measured fill:#d7f0de,color:#102a15
    class A,B,C,D,E measured
```


## 関連資料

- [パッケージと配布署名](PACKAGES.ja.md)
- [使い方と責任分担](USAGE.ja.md)
