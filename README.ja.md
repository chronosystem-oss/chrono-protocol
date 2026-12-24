# Chrono Protocol

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](docs/README.ja.md)
<!-- doc-languages:end -->

メッセージ、添付ファイル、持ち運び可能なメッセージ履歴のための、MLSベースの
エンドツーエンド暗号化コンポーネントです。Rustで実装し、Cとモバイル向けの
連携層を備えています。Chronosystem Co., Ltd. がSafeTap向けに開発しました。

> **プレリリース（ドキュメントは 2026-12-08 更新）。**
> 製品での利用はまだ推奨しません。
> 独立した専門家による暗号統合・鍵管理監査は未実施です。
> 外部監査は任意とし、リリースの必須条件には含めません。
> テストの成功はセキュリティ監査を意味しません。

## 提供するもの

- OpenMLSによるMLS統合。準備済み状態と永続化の契約を含みます。
- 量子耐性を考慮した鍵の共有。MLSの暗号スイートはML-KEM-768＋X25519のhybrid（draft-ietf-mls-pq-ciphersuitesの0x0010）の1つだけで、今記録された通信が将来の量子計算機で解読されること（harvest now, decrypt later）に備えています。送信者を隠す封筒も同じhybridのKEMを使います。署名は従来のEd25519のままです。制約は[他との比較](#他との比較)を参照してください。
- 型とサイズ上限を持つメッセージ、および添付・履歴・参加者情報のコーデック。
- libsodiumを用いた認証付きファイルストリームと、暗号化履歴アーカイブ。
- C ABI、Swift/SPM・Android AAR/Mavenのパッケージ候補。
- Web Workerで動くMLS・添付暗号化・owner別の暗号化IndexedDB。
- 公開可能なダミーテストベクトル、境界テスト、再検証用スクリプト。

既存の暗号ライブラリを組み合わせたもので、新しい暗号プリミティブを発明する
ものではありません。OpenMLS、RustCrypto、libsodiumを利用しています。
Rust のクレート名は `chrono-protocol-*` です。C ABI の関数は `st_mls_*` で始まります。
調査用のlibsignal比較実装やペアワイズのラチェットの実装は、このリポジトリに含みません。
`core/e2ee-ratchet-contract` には、以前のペアワイズ（Olm）のプロファイルの公開の枠組みと移行の契約だけがあります。

## 他との比較

Chrono Protocol は**新しい暗号方式ではありません**。IETF 標準の Messaging Layer
Security（MLS、[RFC 9420](https://www.rfc-editor.org/rfc/rfc9420)）を OpenMLS で使い、
その周りに型付きの本文・添付・履歴の形式を加えたものです。下の表は、このリポジトリと、
3 つのメッセージアプリが公開している E2EE を比べたものです。各出典に書かれていることだけを
載せ、「記載なし」は出典に書かれていないという意味で、機能が無いという意味ではありません。
確認日 2026-11-05。

| | Chrono Protocol（このリポジトリ） | LINE（Letter Sealing v2） | Signal（Signal Protocol） | WhatsApp（Signal Protocol） |
| --- | --- | --- | --- | --- |
| 方式 | MLS（RFC 9420、IETF 標準）を OpenMLS で。暗号スイートは `MLS_128_MLKEM768X25519_AES128GCM_SHA256_Ed25519`（0x0010）の 1 つ | LINE 独自（Curve25519 の ECDH、AES-256-GCM） | X3DH/PQXDH と Double Ratchet。SPQR（Triple Ratchet）を展開中 | Signal Protocol |
| 1 対 1 のテキスト | E2EE | E2EE | E2EE | E2EE |
| グループのテキスト | 1,000 人までの MLS のグループ（追加・削除、全員をサービスの期待する名簿と照合）。1,000 人は MLS の制限ではなく、メッセージと状態の大きさを抑えるためのこのライブラリの上限で、上限を上げた [1 万人の例](examples/README.ja.md#1-万人のグループ)がある。SafeTap は今は 1 対 1 だけで使用 | 50 人以下で E2EE | E2EE | E2EE（Sender Keys） |
| 写真・動画・ファイル | E2EE（libsodium の認証付きストリーム） | E2EE（1 対 1 と 50 人以下） | E2EE | E2EE |
| 1 対 1 の通話 | このライブラリは通話をしない。通話の鍵を作るための MLS の exporter（`group_export_secret`、RFC 9420 §8.5）はある。SafeTap はこれで通話の E2EE を作ったが、サーバーの設定でまだ OFF | E2EE | E2EE | E2EE |
| グループ通話 | このライブラリは通話をしない。同じ exporter が名簿のグループでも使える（ダミーのフレームでだけ確認） | 通信の暗号化だけ | E2EE | E2EE（参加者が変わるたびに鍵を作り直す） |
| 前方秘匿性 | MLS の性質としてあり（RFC 9420 §16） | **非対応** | あり | あり |
| 事後の回復性（PCS） | メンバーが鍵を更新（commit）すれば MLS の性質としてあり。SafeTap の iOS は GSMA RCC.16 v3.0 の間隔（7〜30 日か 50 通）で自分の鍵を更新する（未配布） | 記載なし | あり | 記載なし |
| 耐量子暗号 | 鍵の共有: ML-KEM-768＋X25519 の hybrid（draft-ietf-mls-pq-ciphersuites-07 の 0x0010、IESG に提出済み。HPKE の KEM は draft-ietf-hpke-pq-05 の試験ベクタで確認）。署名は従来（Ed25519）。メッセージの暗号は AES-128-GCM（128 ビットの鍵、NIST の category 1）。封筒用の Privacy Pass のトークンは従来の blind RSA 2048（認可だけに使う）。0x0010 は OpenMLS を vendor してパッチで当てた番号（`openmls_traits`）で、draft が別の番号を割り当てると、それに従う実装とはこの版では通じなくなる。未リリース | 記載なし | PQXDH（2023）、ML-KEM 768 の SPQR（2025 から） | 白書第 10 版に記載なし |
| 送信者のメタデータ | アプリが封筒（`seal_envelope`。同じ hybrid の KEM の HPKE。匿名の回数制限には Privacy Pass のトークン。[使い方](docs/USAGE.ja.md)）で送れば中継サーバーから隠れる。封筒を使わなければ中継サーバーから見える | 記載なし | Sealed Sender で送信者を隠す（2018） | 記載なし |
| バックアップ | 持ち運べる暗号化の履歴の書庫 | LYP プレミアムバックアップ（SGX、2025-06） | E2EE の Secure Backups を選べる（Android のベータ 2025-09、iOS 8.30 で全 OS、2026-09） | E2EE バックアップを選べる（2021-09 発表） |
| ソースコード | 自社のコードは MIT、上流のライセンスは維持（[ライセンスの範囲](LICENSE-SCOPE.ja.md)）。プレリリース | 未確認 | 公開（AGPL-3.0） | 未確認 |
| 第三者の監査 | **未実施** | 未確認 | 未確認 | 未確認 |

出典は英語版の README と同じです。

## 使い方・性能

| 資料 | 内容 |
| --- | --- |
| [使い方・機能マトリックス](docs/USAGE.ja.md) | ローカル導入、iOS/Android入口、本文/添付/履歴の機能、組み込み側の責任 |
| [ベンチマーク表](docs/BENCHMARKS.ja.md) | nativeメモリ、別SafeTap実機10万件の時間/RSS、測定条件、未測定の比較 |

過去のホストRelease試験では、nativeメディア経路で約100MBを暗号化0.59秒・復号0.56秒、
暗号化process最大RSS4.25 MiBで処理しました。高速な処理と小さなメモリ使用量を示す
良い結果です。実機アプリ側の改善と合わせ、[性能の強み](docs/BENCHMARKS.ja.md#性能の強み)に
測定範囲を記載しています。現行SDK候補そのものの速度保証ではありません。

[各環境のパッケージと署名](docs/PACKAGES.ja.md)。

## 構成

| パス | 役割 |
| --- | --- |
| `core/e2ee-protocol` | 型付きペイロード、添付・履歴・参加者情報のコーデック |
| `core/e2ee-mls` | 制限したMLSプロファイルと状態・永続化の契約 |
| `core/e2ee-mls/ffi` | C ABI、ヘッダー、境界テスト |
| `core/e2ee-media` | 認証付きファイルストリームと履歴アーカイブ |
| `core/e2ee-ratchet-contract` | 公開フレーミング・状態遷移の契約 |
| `packages/apple` | Swift actor / local SPM package |
| `packages/android` | JNI / Java AAR / local Maven package |
| `packages/web` | Worker内MLS・添付暗号化・暗号化IndexedDB |
| `test-vectors` | 公開可能なダミー専用テストベクトル |

各コンポーネントは独立したCargoワークスペースとlockfileを持ちます。
依存解決を維持してください。抽出経緯と、その後の候補更新は
[ソースmanifest](provenance/SOURCE-MANIFEST.json)に記録しています。

## 組み込み側の責任

完成したチャットアプリや中継サーバーではなく、組み込み用コンポーネントです。
利用するアプリは、認証済みの本人・端末との紐付け、サーバー側の認可、安全な鍵保管、
リプレイ対策、準備済み状態・送信待ち・履歴の原子的な永続化とCASを実装する必要が
あります。通信経路の保護も必要です。E2EEは通信路の暗号化やメタデータのアクセス
制御を置き換えません。

[アーキテクチャ](docs/ARCHITECTURE.md)、
[Apple向けパッケージ](docs/APPLE-CANDIDATE.md)、
[Android JNI連携](docs/ANDROID-BINDING.md)から確認してください。
候補パッケージは公開済みSDKの配布経路ではありません。
2026-10-30、SafeTap iOSのStagingをローカルSPM候補へ切り替え、iOS 26.5 Simulatorで関連32件成功・skip 0を確認しました。同じSPM版SDKのsmokeと暗号文中継もiPhone2台で成功しました。さらにSafeTapの通常Staging画面から実サーバー経由の双方向チャットを確認し、送受信UI4件・相手側描画・対象サーバーの暗号文とACKを照合しました。全UI/Push/Filesや本番採用を完了した意味ではありません。

## ローカル検証

Rust 1.100.1（ビルド用の固定版。最低対応版は1.91）、Python 3.9以上、Cツールチェーンが必要です。
リポジトリのルートで実行します。次の初期検査はコンパイルしません。
オフラインのmetadata検査には、lockfileで固定した依存がローカルに必要です。

```sh
python3 scripts/verify_extraction.py
python3 -m unittest discover -s scripts/tests -v
for crate in e2ee-protocol e2ee-ratchet-contract e2ee-mls e2ee-media; do
  cargo metadata --locked --offline --format-version 1 \
    --manifest-path "core/$crate/Cargo.toml" > /dev/null
done
```

ネイティブテストには `minisign` を導入し、署名付きの固定版libsodiumソースを、
Git管理対象外のローカルキャッシュへビルドします。グローバルにはインストールしません。

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

環境条件と専用仮想端末の使い方は、[ホスト再検証手順](docs/REPRODUCE-ACCEPTANCE.md)と
[モバイル再検証手順](docs/REPRODUCE-MOBILE.md)を参照してください。
CIは手元だけで流し GitHub Actionsは使いません。`sh scripts/ci_linux.sh`が
固定したLinuxのコンテナで共通CIエントリーポイントを実行します。条件が一致する証跡は再利用し、変更・失敗・未確認ケースに影響する
検査のみを再実行します。

## 検証状況

2026-12-23 と 2026-12-24 に macOS arm64 のホストで確認しました。

| 対象 | 結果 | 限界 |
| --- | --- | --- |
| MLS への適合 | MLS ワーキンググループの公式テストベクター 14 件に合格（16 ファイル、スイート 0x0001〜0x0003）。このライブラリが使うスイート 0x0010 では、無改変の OpenMLS 0.10.0、mls-rs 0.58.2 のそれぞれと同じグループで通信できた | 0x0010 の公式ベクターは無い。安全性の証明や監査ではない |
| 1 万人のグループ | 上限を上げた試験に合格。招待した 9,999 人全員が参加し、以後の変更を全部処理して復号し、作成者と同じ exporter の値に着いた（[1 時間 55 分の 1 回の実行](provenance/MLS-ALL-MEMBERS-20261223.json)）。繰り返し流す試験は、そのうち 1,000 人で同じことを約 15 分で確かめる | 1 台のコンピューターで 6 人ずつ並列に再生した。スマートフォンや中継サーバーでは測っていない。ライブラリとパッケージの上限は 1,000 人 |
| 1,000 人のグループ | 既定の上限のまま、1 回の Commit で 999 人を招待。全員が参加して復号し、作成者と同じ exporter の値に着いた。最大の Commit と Welcome は 2.7 MB で、上限は 4 MiB | ホスト、Android エミュレーター、iOS シミュレーターで実行。実機と中継サーバーでは測っていない |

どれも `python3 scripts/collect_mls_evidence.py` で再現できます。
[記録した結果](provenance/MLS-EVIDENCE-1.38.1-20261224.json)と
[1 万人の例](examples/README.ja.md#1-万人のグループ)も参照してください。

2026-11-05 に、今のパッケージでホストの Rust の試験、C/C++ の ABI の試験、FFI の変異試験、
FIFO の試験を流し直しました。2026-12-24 には、これらを含む共通 CI を固定した Linux のコンテナで
1.38.1 に対して流し、合格しました。今のパッケージでの実機の受入はやり直していません。
Android は、2026-11-07 にソースから作り直した今の AAR で、example アプリ（暗号化した会話と安全機能）を arm64 の API 31・API 36・API 37 の専用エミュレーターで動かしました。実機では、今のパッケージでまだ確かめていません。

2026-10-29時点の記録です。

| 対象 | 確認した範囲 |
| --- | --- |
| ネイティブコア・ABI | ホスト／Linuxテスト、Cの静的・動的リンク利用、上限付き不正入力検査 |
| Apple | シミュレーターのネイティブ実行、Swiftからの利用、専用アプリによるiPhone 2台のMLS・メディア・Keychain実行。iOS 17ランタイムの取得は未解決 |
| Android | 専用arm64環境のAPI 26／API 35で実行。16 KiBページのカーネルを含む。全OS・端末の保証ではない |
| 相互接続 | 仮想環境間でMLS・メディアのダミーを双方向に検証 |
| 配布時の通知 | Cargo、libsodium、Rustランタイム、NDK、MPLの通知文書をハッシュ検証して収集・同梱。正確な適用範囲のレビューは残る |
| 大量履歴 | 別SafeTapのシミュレーターと代表iPhone13Proで10万論理項目の固定メモリ予算・全照合・清掃に成功。既存製品のnative入力を使用。性能表を参照 |

大量履歴試験は小さな公開ダミーメディアを使っています。10万件のMLS配信や、大容量の
実写真・動画の試験ではありません。実機の結果はアプリ全体の測定で、このSDK候補への差し替えや
SDK単体のモバイル速度を検証したものではありません。過去の失敗も証跡に残しています。
[検証範囲](docs/VALIDATION.md)、[リリースゲート](docs/RELEASE-GATES.md)、
[ディレクトリ方針](docs/LAYOUT.ja.md)で、正確な範囲と公開対象・残課題を確認してください。

## セキュリティと開発参加

脆弱性を報告する前に [SECURITY.md](SECURITY.md) を確認してください。
公開の報告に鍵、平文メッセージ、認証情報、個人情報を含めないでください。
脆弱性は、リポジトリのSecurityタブの「Report a vulnerability」から非公開で報告してください。
開発規約とレビュー条件は [CONTRIBUTING.md](CONTRIBUTING.md) を参照してください。

ソース公開と製品利用推奨は別の判断です。残る技術検証、ライセンス上の義務、
リモート公開設定は、READMEやMITライセンスの追加だけでは完了しません。
外部監査の扱いは[リリースレビュー方針](docs/RELEASE-REVIEW-POLICY.md)を参照してください。

## ライセンス

Chronosystemが作成したコード、テスト、アダプター、スクリプト、ドキュメントには
[MITライセンス](LICENSE)を適用します。英語のライセンス本文が正本です。
理解を助けるために[日本語参考訳](LICENSE.ja.md)を用意しています。

同梱コード・依存ライブラリには、それぞれのライセンスが適用されます。
このMITライセンスで再ライセンスされるものではありません。必要な通知とソース提供・
再配布の義務を維持してください。
[適用範囲](LICENSE-SCOPE.md)、[第三者ライセンス](THIRD-PARTY.md)、
[配布通知の同梱](docs/DISTRIBUTION-NOTICES.md)を参照してください。

[起動できる学習用サンプル](examples/README.ja.md)：iOS・Android・Webで、サーバー不要のダミー暗号化会話を試せます。
