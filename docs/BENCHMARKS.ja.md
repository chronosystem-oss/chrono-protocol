# ベンチマークと測定範囲

<!-- doc-languages:start -->
[English](BENCHMARKS.md) | **日本語** | [Français](BENCHMARKS.fr.md) | [Español](BENCHMARKS.es.md) | [العربية](BENCHMARKS.ar.md) | [简体中文](BENCHMARKS.zh-Hans.md) | [繁體中文](BENCHMARKS.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

2026-10-29更新。既存の実測記録であり、速度の保証値ではありません。
ドキュメント追記のための再測定はしていません。MBは1,000,000 B、MiBは1,048,576 B。
RSSはプロセス生存期間の最大値で、暗号処理だけの割当量ではありません。
physical footprintは別のOS指標です。

## 性能の強み

**nativeストリーム処理では、約100MBを1秒未満で暗号化・復号した実測があります。**
過去のホストRelease試験で、100,177,920 Bを暗号化約0.590秒、復号約0.558秒で処理し、
暗号化processの最大RSSは約4.25 MiBでした。全復元の一致と改竄拒否も確認しています。
小さなメモリで高速に処理できる、有望な結果です。

| 確認できた強み | 根拠と範囲 |
| --- | --- |
| 高速なnativeストリーム処理 | 約100.2MBの暗号化0.590秒／復号0.558秒。下表の歴史的ホスト単発測定 |
| 大きな入力でも小さい処理メモリ | 約33.1MBと100.2MBの両条件で暗号化process最大RSS4,456,448 B（4.25 MiB） |
| アプリ側の書出し・復元も改善 | 直前run比で書出し約23%短縮、復元約29%短縮。実機各1回の段階時間比較 |
| 検証を保ったままの改善 | 暗号認証・改竄拒否を維持し、実機10万件の本文/添付全照合と固定メモリ基準に合格 |

ストリーム測定は独立SDK切出し前の既存media経路で、現行候補そのものの速度保証では
ありません。比較harnessや他製品の数値は配布せず、公開可能な[測定集計](benchmarks/host-stream-exploratory-20261025.json)だけを掲載しています。

## 測定マトリックス

| 処理 | 環境・構成 | データ・回数 | 時間 | 最大RSS | 証跡・解釈 |
| --- | --- | --- | --- | --- | --- |
| 過去のnative stream速度試験 | ホスト / Rust 1.98.1 Release / libsodium 1.0.22 | 約100.2MB、単発、圧縮なし | 暗号化0.590秒／復号0.558秒 | 暗号化4.25 MiB | [集計](benchmarks/host-stream-exploratory-20261025.json)。現行SDK候補・iPhone・安定した分位値の測定ではない |
| native履歴・参加者情報のstream | macOS arm64 / Debug | 10万本文＋1,000 roster、独立processの1ケース | 速度ベンチとしては未記録 | 34,734,080 B（33.12 MiB） | [native記録](benchmarks/native-memory-20261028.json)。アプリDB/UIを含まない |
| native認証付きstream暗号化/復号 | macOS arm64 / Debug | 公開パターン128 MiB＋17 B、独立1ケース | 速度ベンチとしては未記録 | 4,653,056 B（4.44 MiB） | 同記録。bounded IOの確認で、iPhone性能ではない |
| SDK実機2台のMLS/media整合性 | iPhone 11 Pro＋13Pro / iOS 26.7.1 / 専用Release app | ダミー端末間交換、4 MiBの全byte一致 | 遅延分布は未測定 | 未報告 | [SDK実機結果](VALIDATION.md)。機能検証のみ |
| SafeTap作成＋書出し | iPhone 13 Pro / iOS 26.7.1 / 最適化有効StagingRelease | 100会話、本文99,998＋下書き2、1回 | phase全体1,150.3秒（19.2分） | 706,854,912 B（674.11 MiB） | [アプリ記録](benchmarks/application-history-20261029/summary.json)。アプリ/DB/ファイル処理を含む |
| SafeTap復元＋全件照合 | 同じ端末・構成・run | 原本10,000＋preview 9,998、本文/順序/roster全照合 | phase全体1,011.0秒（16.8分） | 930,594,816 B（887.48 MiB） | 固定1 GiBのRSSとfootprint増分guardに合格 |
| SafeTap対象限定清掃 | 同じ端末・構成・run | 試験対象metadata/history0、data directory不在 | phase全体543.9秒（9.1分） | 980,008,960 B（934.61 MiB） | 既存owner認可で清掃。実機DB全体の独立監査ではない |

SafeTap試験は**既存製品のMLS/mediaライブラリ**を使い、この独立SDK候補へは差し替えて
いません。小さな公開1pixel画像を使い、アーカイブ平文は26,147,306 B（約26.1 MB）。
5 GBの実メディアや10万件の実MLS配送の試験ではありません。phase全体には起動・検査も
含みます。1回の実行からp50/p95は出せず、アプリ処理時間を暗号のスループットに換算しません。

[直前run集計](benchmarks/application-history-20261029/before.json)。

## アプリの段階別比較

台帳の開始→完了の単調時計差分です。起動・段階間の検査を含むphase全体とは異なります。

| 段階 | 直前の改善前run（秒） | 合格run（秒） | 合格run完了時の最大RSS（MiB） |
| --- | ---: | ---: | ---: |
| データ作成 | 566.4 | 607.0 | 410.88 |
| 書出し・seal | 645.5 | 496.0 | 674.11 |
| 復元 | 705.0 | 497.1 | 693.91 |
| 全件照合 | 当時のphase時間上限で未完 | 343.5 | 887.48 |
| 清掃 | 中断後の別清掃317.4 | 306.0 | 934.61 |

直前runは全件照合中に固定1 GiBを超え、添付全件照合の前に中断しました。改善したのは
アプリのrevision追跡・独立metadata一括取得・一時objectの寿命で、暗号検証と永続化は
維持しています。合格runの停止予算は事前に1,800/1,800/600秒へ固定。以前の復元/照合は
1,200秒でした。予算変更を速度改善として扱いません。各1回の比較で統計的な優位は示さず、
データ作成は遅くなったことも明記します。

## まだ比較できない項目

| 項目 | 現状 | 公表可能な比較に必要な条件 |
| --- | --- | --- |
| MLS送受信p50/p95、毎秒件数 | この証跡では未確定 | 本文サイズ/人数固定、warm-up、標本数、artifact hash、保存方式 |
| libsignal/LINEより速いか | その主張はしない | 同じ安全性・返信交互・状態復元・DB永続化・hardware。研究用pairwise候補はこの製品ではない |
| モバイルmedia MiB/s | 未測定 | サイズ固定、暗号化/復号分離、端末/storage/温度、Release反復測定 |
| SDK/packageサイズ | 安定配布物のサイズは未公表 | target/architecture、static/dynamic、strip/LTO、通知文書、圧縮物とapp組込後の区別 |
| 全端末・数GB履歴 | 未検証 | 代表端末/storageと実メディア。1pixel試験から外挿しない |

## 再試験

nativeメモリは[ホスト手順](REPRODUCE-ACCEPTANCE.md)に従い、検証済みsodiumへのpathを
指定して`python3 scripts/measure_native_memory.py`を使います。既存caseのbuild/選択と
新しいGit対象外receiptの生成を行い、実件数・OSのRSS単位を検査します。文章修正だけで
再実行しません。SDK実機整合性は[実機手順](PHYSICAL-ACCEPTANCE.md)を参照。
アプリ実測は公開可能な集計の持込みで、このrepoにSafeTapアプリはありません。
独立SDK候補の性能として使う前に、組み込み先アプリで別途確認してください。
