# 検証範囲と未確認事項

<!-- doc-languages:start -->
[English](VALIDATION.md) | **日本語** | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | [繁體中文](VALIDATION.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](VALIDATION.md) · 2026-12-23

既存のhost/Linux、C静的／動的・C++、上限付き不正入力・FIFO拒否、仮想OS間双方向MLS／mediaを記録しています。独立した2台のiPhoneのダミー試験と、arm64 Android API 26/35（16KiBページを含む）も確認しました。新版Rust1.99.1のパッケージ確認と学習サンプルは、別の仮想端末試験記録です。

iOS 17はビルド下限でありランタイム未確認です。全端末・work profile・Push・Files・ロック状態・実利用の鍵復旧を網羅しません。過去の依存スキャンは該当脆弱性0件と保守終了警告RUSTSEC-2026-0173が1件ですが、最新安全性の保証ではありません。ドキュメント変更のために暗号や実機試験を再実行しません。

最終の限定点検で、署名の差し替え競合、梱包へのローカル設定混入、Webの保存読込失敗／画面復帰、Android試験の入力・清掃境界を修正しました。変更箇所を再現・回帰検証し、未変更の暗号・実機性能試験は再実行していません。配布用READMEは7ロケールを含め、文書横断リンクは同じ版のソースタグを参照し、そのタグがpushされた後に開けます。

2026-12-23に、MLSワーキンググループの公式テストベクター14件（16ファイル、スイート0x0001〜0x0003）と、無改変のOpenMLS 0.10.0・mls-rs 0.58.2とのスイート0x0010での相互運用を確認しました。1万人のrosterグループも、上限を上げたホストの試験で招待した9,999人全員の参加・復号・鍵の一致を確認しました。0x0010の公式ベクターは無く、安全性の証明や監査ではありません。ライブラリとパッケージの上限は1,000人です。

## 必須の契約・注意

結果は記録された入力・版・ツール・環境の範囲に限ります。同一条件の成功証跡は再利用し、変更・失敗・未確認事項に関係する最小範囲を再試験します。元の失敗を成功へ書き換えず、文書変更だけで暗号／実機／性能を再測定しません。

## 関連資料

- [ベンチマークと測定範囲](BENCHMARKS.ja.md)
- [`MLS-ALL-MEMBERS-20261223.json`](../provenance/MLS-ALL-MEMBERS-20261223.json)
- [ホスト検証の再実行](REPRODUCE-ACCEPTANCE.ja.md)
- [モバイル検証の再実行](REPRODUCE-MOBILE.ja.md)
- [Apple実機の限定検証](PHYSICAL-ACCEPTANCE.ja.md)
- [パッケージと配布署名](PACKAGES.ja.md)
- [`MLS-EVIDENCE-1.38.1-20261224.json`](../provenance/MLS-EVIDENCE-1.38.1-20261224.json)
- [`MLS-EVIDENCE-20261224.json`](../provenance/MLS-EVIDENCE-20261224.json)
- [`MLS-EVIDENCE-20261223.json`](../provenance/MLS-EVIDENCE-20261223.json)
- [`FINAL-REVIEW-20261029.json`](../provenance/FINAL-REVIEW-20261029.json)
