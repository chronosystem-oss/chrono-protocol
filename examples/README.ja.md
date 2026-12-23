# ローカル学習用サンプル

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](../docs/README.ja.md)
<!-- doc-languages:end -->

[English](README.md)

| 環境 | 起動方法 | 利用SDK |
| --- | --- | --- |
| [iOS](ios/README.md) | XcodeGenで生成するSwiftUIアプリ | ローカルSPM |
| [Android](android/README.md) | Java Activity・SDKツールでAPK作成 | SHA256を固定したAAR |
| [Web](web/README.md) | ブラウザー画面・専用Worker | ビルド済みWASM |

Alice／Bobの新規鍵作成→公開鍵の直接確認・固定→セッション確立→暗号文だけを
受け渡す送信相当処理→復号→暗号化した返信の確認を試せます。改ざん拒否も確認します。
実アカウント・サーバー・秘密の設定は不要です。表示は固定の成功／失敗メッセージのみです。
ボタン連打を防ぎ、再実行時は新しいセッションを作ります。

2つ目のボタン **Run security features** では、新しいダミーの本人で次を確かめます。

| 手順 | 確かめること |
| --- | --- |
| 1 安全番号とQR | 両側で同じ60桁になる。BobのQR（65バイト）は一致し、鍵を差し替えたQRは一致しない |
| 2 通話の鍵 | MLSのexporter（`group_export_secret`）で、両側が同じ32バイトの鍵を得る |
| 3 鍵の更新 | `update`→`merge`／`receive_control`で両側がepoch 1から2へ進み、通話の鍵が変わる。更新後のメッセージは届き、更新前の状態では読めない |
| 4 3人のグループ | `roster_*`：CarolのメッセージをAliceとBobが読める。違う参加者一覧でCommitを受けると拒否される。外したCarolは送信も新しいメッセージの解読もできない |
| 5 使われなかったKeyPackage | `inspect_key_packages`でDaveの未使用のKeyPackage 3つを一覧し、`discard_key_packages`で2つを消す（古いrevision・知らない参照は拒否）。消したKeyPackageへのWelcomeでは参加できず、残したものでは参加できる |
| 6 封筒（送信者の秘匿） | `sealed_key_rotate`／`sealed_key_verify`／`seal_envelope`／`open_envelope`：Graceの署名付きの封筒の鍵が確かめられる（版を偽ると拒否）。FrankのMLSのメッセージをGraceの受け箱宛てに包み、開いてからMLSで認証する。別の受け箱では開けない。epoch 1で送ったメッセージはepoch 2へのCommitの後でも開ける |

手順ごとに固定の1行を、画面とOSのログ（iOSは`Logger`のsubsystem `jp.co.chrono.examples`、
Androidはlogcatのtag `ChronoExample`、Webはconsoleの`[chrono-example]`）に出します。
出すのは手順名・数・epoch・拒否のstatusだけで、鍵・状態・暗号文・安全番号の数字・
exporterの値・平文は出しません。送信者の秘匿・回数の制限・作り直し後の再送は
サーバーとアプリ側の機能のため、ここでは扱いません。

## 1 万人のグループ

それぞれ別の本人鍵を持つ 1 万人を、1 つの roster グループに入れるコマンドラインの例です。
必要なのは Rust だけです。

```sh
cargo run --release --locked --manifest-path core/e2ee-mls/Cargo.toml \
  --features large-roster --example large_group
```

作成者が 10 回の Commit で全員を追加します。10 回それぞれの追加分から選んだ 20 人が実際に参加し、
その後の Commit を全部処理してメッセージを復号し、exporter の値が一致することを確かめます。
鍵の更新、メンバーの削除、改ざんしたメッセージの拒否、10,001 人目の拒否も確かめます。
残りの人はツリーに入っているだけで、参加の処理はしません。2 つの引数は、
グループの人数と参加させる人数です。`-- 2000 10` は小さな実行で、`-- 10000 1000` は記録した試験と
同じ内容です（約 15 分）。`-- 10000 9999` で全員が参加します（Apple M1 Pro で 1 時間 55 分）。参加する人は最大 6 スレッドで 1 人ずつ順に処理するので、増やすと時間は
延びますが、メモリは増えません（約 3 GB）。

`large-roster` の feature は、この例と試験だけのために上限を上げます。ライブラリ、iOS・Android・Web の
パッケージ、C ABI の上限は 1,000 人で、スマートフォンや中継サーバーでの 1 万人は測っていません。

`python3 scripts/collect_mls_evidence.py` は、同じグループの試験に加えて、MLS ワーキンググループの
テストベクターと `tests/mls-conformance` の相互運用の試験を流し、ログを `.cache/mls-evidence/` に書きます。

## アプリの例の範囲

両者は同一プロセス内で動き、状態はメモリー内のみです。実サービスの認証・配送・
永続保存・Push・添付選択・バックアップ画面は含みません。製品では、送信前に
prepared state／outbox／履歴を原子的に永続化し、本人・端末の公開鍵確認、配送ACK、
アカウント世代の管理、安全な鍵保管を実装してください。
[利用ガイド](../docs/USAGE.ja.md)と[Webの暗号化保存](../packages/web/README.md)を参照してください。
GC等に残るコピーの完全消去は保証できません。秘密情報をログに出さないでください。

成果物・使い捨てデバッグ鍵は無視対象の`.cache/`内に生成します。
公開用抽出にはソースと説明のみ含め、push・公開・実機インストールは行いません。
