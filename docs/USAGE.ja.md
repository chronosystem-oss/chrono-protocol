# chrono-protocolの使い方

<!-- doc-languages:start -->
[English](USAGE.md) | **日本語** | [Français](USAGE.fr.md) | [Español](USAGE.es.md) | [العربية](USAGE.ar.md) | [简体中文](USAGE.zh-Hans.md) | [繁體中文](USAGE.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

2026-10-29。プレリリース候補をローカルソースから組み込むための案内です。
crates.io / Swift Package Manager / Mavenの公開インストール先はありません。
Cargoは`publish = false`のままです。存在しない配布バージョンを指定しないでください。

## 機能と分担のマトリックス

| 機能 | コンポーネントが提供するもの | 組み込み側の責任・制約 |
| --- | --- | --- |
| 複数人のグループ | `roster_*` の操作：自分を含めて1,000人までで作成（`roster_open`）、参加（`roster_join`）、追加（`roster_add`）、削除（`roster_remove`）、自分の鍵の更新（`roster_update`）、自分のCommitのmerge/clear、他のメンバーのCommitの受信（`roster_receive_control`、AddとRemoveだけ）、本文のバイト列の送受信、外された・使い終わったグループの削除（`roster_retire`）。参加と受信したCommitは、MLSのメンバーが呼び出し側の期待する名簿と完全に一致するときだけ受け付ける。全員のcredentialと署名の公開鍵をpinする。`group_export_secret`もこのグループで使える | 誰が入るかの決定（認証サービス）、同時のCommitの順番（配送サービス）、抜けたい人を他のメンバーが外すこと、最大4 MiBのCommitとWelcomeを運ぶこと（999人を一度に招待すると、どちらも2.7 MB。`seal_envelope`には入らない）。本文の上限は1 MiBのまま。1.38.0より前の版は、100人を超えるグループを拒否する。外部からの参加、単独の提案、添付・制御メッセージは無い |
| MLSメッセージ | 制限したOpenMLSプロファイル、KeyPackage/Welcome、binding付き本文、epoch/control操作、読み取りだけのRFC 9420 exporter（`group_export_secret`：label 1〜64バイトのASCII、context 256バイトまで、出力16〜64バイト、今のepoch、自分のCommitが未確定なら拒否） | 本人/端末の認証・登録と相手の公開鍵検証。任意のgroup policyを保証しない |
| 使われなかったKeyPackage | `inspect_key_packages`は状態に残っている未使用のKeyPackage（参照、not_before、not_after）を返す。`discard_key_packages`は指定したものの秘密鍵を消す（参照1〜1,024個、`expected_revision`、すべてか何もしないか）。1つで状態のJSON上限32MiBのうち約31KBを使う | 公開したKeyPackageのうち、使われた・期限切れ・取り下げたものを判断して消す。自動では消えない。消したKeyPackage宛てのWelcomeでは参加できない |
| 封筒（送信者の秘匿） | `sealed_key_rotate`は端末の16バイトの受け箱を受け取り、封筒の鍵（X-Wing、HPKEのKEM 0x647a。1つ前の鍵も残す）と新しい32バイトのアクセス鍵（`secret`で返し、状態には残さない）を作り、受け箱・アクセス鍵・封筒の鍵をまとめてidentityの鍵で署名して返す。`sealed_key_verify`は相手が公開した鍵・受け箱・アクセス鍵をまとめて確かめる。`seal_envelope`はMLSのメッセージを丸ごと受信者の16バイトの受け箱宛てに包む（256KiB以下）。`open_envelope`は状態を変えずに開く。`wire_routing`は開いたMLSのメッセージのrouting bindingを、グループを選ぶための未認証の手がかりとして返す（認証は`receive_bound`が行う）。封筒の鍵が守るのは外側の層だけ。今の鍵か、残している1つ前の封筒の秘密鍵を後で手に入れた人は、その鍵を使っていた間に取っておいた封筒を開け、中のrouting bindingから両者のcredential（つまり送信者）・会話・グループ・メッセージのIDを知ることができる（本文はMLSのグループの秘密が無いと読めない）。鍵を30日ごとに回すと、この範囲は最長で約60日。`receive_bound`の応答の`epoch`は処理の後のグループの今のepochで、Commitの後に過去のepochの封筒を読むと封筒のepochより大きい。グループは過去3つまでのepochのメッセージの秘密を、それぞれ新しいCommitで過去になってから7日（端末の時計で数える）残すので、新しいCommitの後に届いた封筒も復号できる。状態を書くグループの操作のたびに、新しいCommitが無くても、まず古い過去のepochを消す。今のepochは消さない。この規則の前に書かれた状態の過去のepochは時刻の記録が無いので、次のそうした操作で消える。`sealed_token_request`はPrivacy Passのトークン（RFC 9578の0x0002、blind RSA 2048）を1〜20個blindし、発行者の鍵（最大2つ。SHA-384のRSASSA-PSSの正規のSPKIで2048ビットのものだけ）の最初の鍵で要求を`wire`に、blindの状態を`secret`に返す。`sealed_token_finalize`は発行者のblind署名を確かめた354バイトのトークンにする。`send_bound`の本文には暗号化した中身の中に通報用のtagが付く（送信者のidentityの鍵が環境・thread・双方のcredential・logical id・本文を隠すcommitmentに署名）。`receive_bound`は固定済みの相手の鍵で確かめて`report_nonce`・`report_signature`を返すので、受信者は後で本文を出さずに送信者を中継サーバーに示せる。前の版の受信者はtag付きのメッセージを拒否する。`send_bound_attachments`・`send_bound_control`にはtagが付かず、`receive_bound`はtagの無い本文も受け付けるので、中継サーバーに配送の記録が残らない封筒で本文を受けるアプリは、添付が無く`report_nonce`・`report_signature`の無い封筒の本文を隔離する | 利用者ごとのトークンの発行と数え、封筒1つにトークン1つの使用、finalizeまでblindの状態を端末に残すこと、アクセス鍵の中継サーバーへの登録、封筒の鍵・受け箱・アクセス鍵の配布、送信者を持たない配送、鍵の更新、残した過去のepochの秘密による前方秘匿性の弱まりの受け入れ |
| 状態と配送 | 準備済みの次状態と暗号文、型付きframe | 状態/outbox/履歴のDB原子保存とrevision CAS、relay配送/ACK/再試行 |
| 添付 | 認証付きstream暗号化/復号、期待digest、owner/thread/representation binding | 安全な鍵保管、認証済みmanifest配送、private pathとcache方針 |
| 履歴バックアップ | 可搬codec、暗号stream、段階復元callback | 復旧鍵のUI/保管、DB stagingと原子activation、Files/cloud連携、保持方針 |
| 取消 | 協調cancelと部分結果を公開しない契約 | UI thread外worker、callback寿命、操作lease、UI状態、再試行 |
| Replay/古い状態 | nativeプロトコル検証とcontext固定の契約 | 永続dedup、世代fence、rollback防止。snapshotだけでは不十分 |
| iOS | C ABI、private XCFramework候補、Swift利用例 | Keychain/file protection方針、sandbox、ライフサイクル |
| Android | private arm64 JNI/AAR候補と試験consumer | Keystore/app storage、DB/worker寿命。API 26/35試験は全版保証ではない |
| Web | Worker内MLS・STMEDIA1添付・暗号化IndexedDB/CAS | PlaywrightのChromium・Firefox・WebKitエンジンで確認。認証・鍵解除・復旧はホスト側。WebアーカイブAPIは未対応、Safari/Firefoxの製品版・モバイルのブラウザーは未確認 |
| サーバー/Push/通報 | 完成したrelay/Push service/通報UIは提供しない | 認可、metadata制御、通信経路暗号化、通知privacy、利用者同意の通報 |
| 実験pairwise engine | framing/transition契約のみ | 研究用libsignal/Olm候補は対象外。搭載済みengineとして案内しない |

## ローカルで始める

1. [構成](ARCHITECTURE.md)、[セキュリティ](../SECURITY.md)、[第三者依存の範囲](../THIRD-PARTY.md)
   を読み、固定lockと上流通知を維持します。
2. `rust-toolchain.toml`の固定Rust、Python 3.9以上、`minisign`、Cツールチェーンを用意します。
   コンパイルしない初期検査はREADMEを参照。
3. 署名付き固定sodiumをGit対象外cacheへbuildし、必要な組込み境界を検証します。

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

これはコンパイルを伴う利用手順であり、この文章追加のために実行したという意味では
ありません。最適化版は[ホスト手順](REPRODUCE-ACCEPTANCE.md)と`scripts/build_release.sh`
を確認。macOSではfull Xcode、`MACOSX_DEPLOYMENT_TARGET`、規定のno-strip設定を明示します。
4. Appleは[package組立とSwift import](APPLE-CANDIDATE.md)、[mobile手順](REPRODUCE-MOBILE.md)
   を参照。候補にはChronoMLS/ChronoMediaのdevice/simulator arm64 sliceがあります。
   [Swift module consumer](../tests/apple_module_smoke.swift)と
   [2者間fixture](../tests/apple-device/Conversation.swift)が利用例です。
5. Androidは[JNI/AARの入力・所有権・取消契約](ANDROID-BINDING.md)を参照。
   [NativeBridgeProbe.java](../tests/android/jp/co/chrono/protocol/NativeBridgeProbe.java)は
   試験consumerで、完成したAndroidアプリ設計ではありません。

## アプリのIO順序

```mermaid
sequenceDiagram
 participant UI
 participant DB as owner別ローカルDB
 participant Worker as native worker
 participant Relay as 認証済みrelay
 UI->>DB: 履歴を読み購読
 DB->>Worker: 現在状態と期待revision、binding付き操作
 Worker-->>DB: provisionalな次状態と暗号文
 DB->>DB: state/outbox/historyを原子CAS
 DB-->>UI: commit済み変更を公開
 DB->>Relay: commit済みoutboxを配送
 Relay-->>DB: 認証済みenvelope受信
 DB->>Worker: 現在状態で検証/復号
 Worker-->>DB: provisional結果
 DB->>DB: state/dedup/historyを原子CAS
 DB-->>UI: commit後に公開
 DB->>Relay: 永続受理後にACK
```

競合したら再読込・再評価します。commit失敗後の暫定暗号文の送信や暫定平文の公開は
しません。速度を合わせるために署名/owner/binding/永続化の確認を外さないでください。

## ABI・鍵の扱い

| 境界 | 必要な使い方 |
| --- | --- |
| MLS C | stateをmetadataに入れない`st_mls_evaluate_separate`を優先。同期呼出しが返るまで入力bufferを保持 |
| 結果所有権 | response/stateをcopy/decode後、元の完全なresultを`st_mls_free_separate`で1回解放。子bufferを別途freeしない |
| 状態の部分 | 返るstateはcompact。以前のJSONのstateも読める。1.2.0から、stateの中のOpenMLSの値はバイナリで持つ。1.2.0は前の版が書いたstateを読めるが、前の版は1.2.0が書いたstateを読めない（ネイティブのAPIはstatus 8を返す）。stateを古い版のライブラリに戻さない。全会話の読み書きを避けるには、`state_split`で1回変換し、核・KeyPackageの在庫・グループごとを別の暗号化した行に保存。核と操作に要る部分だけを入れ物（`STMLSPT1`）で渡す：`group_*`はそのグループ、`key_package`・join・在庫の読み出しは在庫、`inspect_groups`は全グループ、旧い単一グループの操作は選択中のグループ。返った部分は全部書き、返ったgroup idは消す（1つのtransaction）。足りない部分は失敗で止まる。1台で持てるグループは、2人のグループとrosterのグループを合わせて2,048（1.39.0より前は256で、それを超えたstateを古い版は読めない）。全体のstateは数百グループで32 MiBの上限に当たるので、それ以上を見込むなら部分に分けて保存する。`group_inspect`（1.39.0）は、核とそのグループの部分だけから、2人のグループ1つのepochと未確定のCommitの有無を返す。メッセージの処理では`inspect_groups`の代わりに使う |
| 秘密の保存 | stateは秘密を含む。owner別に暗号保存し、state/鍵/平文/authenticatorをログに出さない |
| Media | verified cancellable APIを優先。openは信頼できる期待digestと正確なbindingを使い、未信頼file自身のdigestを期待値にしない |
| Worker/callback | native処理は同期なのでUI threadで実行しない。callbackの寿命・借用buffer契約を守り、throw/native再入をしない |
| 復元 | stagingは非表示。全認証/schema検証と原子activationの後だけ公開。abortでactive履歴を置換しない |
| 鍵保管 | 秘密鍵は端末管理のstorageへ。SDKはKeychain/Keystore設定やアカウント復旧serviceを自動提供しない |

正確なbyte上限/statusは[MLS header](../core/e2ee-mls/ffi/include/safetap_mls.h)と
[media header](../core/e2ee-media/include/safetap_e2ee_media.h)を参照。
割当/解放の例は[C](../tests/c_abi_smoke.c)と[C++](../tests/cpp_abi_smoke.cpp) consumerに
あります。固定identity/鍵・hostのfile配送は試験fixture用で、製品登録/通信の手本ではありません。

出荷前に[性能](BENCHMARKS.ja.md)と[リリースゲート](RELEASE-GATES.md)を確認してください。
成功結果の再利用は入力が一致する範囲だけとし、別artifactには影響範囲の検証が必要です。

[ローカルパッケージと署名検証](PACKAGES.ja.md).


## native stagingの清掃とopaque ID

2026-10-30。nativeファイル変換が異常終了すると、出力先のprivate親ディレクトリに、暗号化時は暗号文、復号時は平文を含む`.st-e2ee-<32桁小文字hex>.partial`が残る場合があります。stage名はSDK内部の乱数で、ホストには返されず、journal行との個別照合はできません。清掃時は、その物理ディレクトリを使う全owner・プロセス・拡張・workerが守る排他を取得し、新規操作を止め、進行中操作が0と確認できる間だけ孤児stageを清掃します。確認できなければ延期します。共有場所や名前一致だけでは削除しません。最終出力とDB採用のjournal照合は別に行います。archive/roster IDはopaque識別子で、パスへ直接連結しません。Web Blob APIにnative清掃APIはありません。

清掃はunlinkのみとし、上書き・切り詰め・shredは禁止です。stageがhard linkによって公開済み出力と同じinodeを共有する場合があるためです。symlinkを追跡せず通常ファイルであることを確認し、保持中の親ディレクトリFD基準のunlinkatを用い、再帰削除しません。
