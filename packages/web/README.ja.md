# Web/WASM・暗号化DB API

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](../../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](README.md) · 2026-10-29

`initialize`後に専用Workerから`evaluateSeparate`を呼びます。window上の実行は拒否します。`sealMedia`／`openMedia`はnative互換STMEDIA1（XChaCha20-Poly1305 secretstream、1MiB chunk、最大10MiB）を扱います。認証済みmanifestからkey32B／binding 65B／長さ／SHA256を得て、全MAC・FINAL・長さ・EOFを検証するまで平文Blobを返しません。Webのarchive/backup APIは未実装です。

BrowserVaultはowner・generation別AES-256-GCMとIndexedDBを使います。デフォルトは非抽出CryptoKeyをDBへ保存し、externalKey指定時は保存せず、鍵確認recordで誤鍵を拒否します。鍵はAES256・encrypt/decrypt・非抽出が必要です。ownerは認証済み情報から決めます。revisionを読む→stateを読む→評価→state/outbox/historyを単一CAS transactionで保存→配送の順序です。ACK後のoutbox削除も原子的です。

取消・保存失敗・競合は旧状態を保持します。revokeは旧鍵と記録を破棄して世代tombstoneを残す破壊操作で、履歴移行ではありません。closeはhandleを無効化します。record 32MiB、commit 64MiB／256項目、listIDs最大1000件（辞書順）、鍵ごとに暗号記録100万件までです。quota・eviction・解除／復旧・鍵移行・全DB rollback検出アンカーはホスト側です。

XSS・同一origin悪意コード・全profile窃取を防ぐハードウェア隔離ではありません。JS／Blob／GCや上流wrapperのコピー完全消去は保証しません。PlaywrightのChromium・Firefox・WebKitエンジンで確認済み、Safari/Firefoxの製品版とモバイルのブラウザーは未確認です。sodium JS 0.8.4／runtime 1.0.22を固定し、上流ISC文書を同梱します。

最終の限定点検で、署名の差し替え競合、梱包へのローカル設定混入、Webの保存読込失敗／画面復帰、Android試験の入力・清掃境界を修正しました。変更箇所を再現・回帰検証し、未変更の暗号・実機性能試験は再実行していません。配布用READMEは7ロケールを含め、文書横断リンクは同じ版のソースタグを参照し、そのタグがpushされた後に開けます。

保存・鍵作成・失効・ACK削除はIndexedDBのstrict durabilityを必須とし、未対応はdurability_unavailableで拒否します。完全DB巻戻しや機器喪失の保証ではありません。VaultError.codeでrevision_conflict、stale_generation／closed、quota_exceeded、storage_error／aborted等を区別します。取消成功はcancelled（nameはAbortError）。commit開始以降の遅い取消では実際の保存結果を優先し、global例外を漏らしません。認証済みACK後はacknowledgeOutbox({expectedRevision, ids, signal})で1〜256個の重複なしIDを原子的に削除でき、state暗号文・revision・history・鍵使用数を変えず再暗号化0回です。新しいstate保存との競合は再読込・再照合が必要です。既存commitのdeleteOutboxも維持します。Task取消／thread割込みは同期MLS処理を止めないため、ホストは世代とCASで古い結果の採用を防ぎます。

現行Rustソースでは、bridge入出力、所有する送信Operation（Send / SendBound / SendBoundAttachments / SendBoundControl）の本文、最後の参照が解放された共有保存bytesを消去します。sodium状態はmedia wrapperが消去します。生存するsnapshotはbytesを保持し、上流MLSやserializerの全中間コピーの消去は保証しません。旧同梱WASMに反映済みとは扱いません。MLS拒否はMlsError.status、JS入力形状はTypeErrorで区別します。外部versionchangeや接続閉鎖後の読み書きはclosedになり、DBを暗黙に再作成しません。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

添付の期待digest・key・binding・長さは認証済みmanifestから得ます。未信頼ファイル自身から期待値を決めず、全認証・FINAL・長さ・EOF確認前に平文を公開しません。取消／失敗で部分結果を公開しません。

nativeファイル変換が異常終了すると、出力先のprivate親ディレクトリに、暗号化時は暗号文、復号時は平文を含む`.st-e2ee-<32桁小文字hex>.partial`が残る場合があります。stage名はSDK内部の乱数で、ホストには返されず、journal行との個別照合はできません。清掃時は、その物理ディレクトリを使う全owner・プロセス・拡張・workerが守る排他を取得し、新規操作を止め、進行中操作が0と確認できる間だけ孤児stageを清掃します。確認できなければ延期します。共有場所や名前一致だけでは削除しません。最終出力とDB採用のjournal照合は別に行います。archive/roster IDはopaque識別子で、パスへ直接連結しません。Web Blob APIにnative清掃APIはありません。清掃はunlinkのみとし、上書き・切り詰め・shredは禁止です。stageがhard linkによって公開済み出力と同じinodeを共有する場合があるためです。symlinkを追跡せず通常ファイルであることを確認し、保持中の親ディレクトリFD基準のunlinkatを用い、再帰削除しません。

## 共通の実行例・図（原文）

```js
import {initialize,evaluateSeparate,BrowserVault} from '@chronosystem-oss/chrono-protocol';
await initialize();
// Authenticate the owner first. unlockedKey is an app-supplied non-extractable
// AES-256-GCM CryptoKey; its unlock/recovery mechanism belongs to the app.
const vault = await BrowserVault.open({owner:'env1.account.device',generation:1,
  externalKey:unlockedKey});
const revision = await vault.revision(); // Capture BEFORE reading/evaluating.
const current = await vault.read('state');
const prepared = evaluateSeparate(requestJSONBytes,current ?? new Uint8Array());
// For a state-transition operation only (read-only operations return empty state):
await vault.commit({expectedRevision:revision,state:prepared.state,
  outbox:[{id:logicalMessageID,bytes:prepared.metadata}],history:[]});
// Only now may the host send the staged outbox data.
```

```sh
wasm-bindgen .cache/package-target/wasm32-unknown-unknown/release/chrono_protocol_web.wasm \
  --target web --out-dir packages/web/wasm
cd packages/web
npm ci --ignore-scripts
npm test
npm run test:types
npm run test:browser
CHRONO_NATIVE_INTEROP=/absolute/path/to/chrono_mls_interop npm run test:native
CHRONO_NATIVE_MEDIA=/absolute/path/to/chrono_media_interop npm run test:media-native
```


## 関連資料

- [使い方と責任分担](../../docs/USAGE.ja.md)
