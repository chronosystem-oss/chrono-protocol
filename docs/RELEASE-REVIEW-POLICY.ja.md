# リリースレビュー方針

<!-- doc-languages:start -->
[English](RELEASE-REVIEW-POLICY.md) | **日本語** | [Français](RELEASE-REVIEW-POLICY.fr.md) | [Español](RELEASE-REVIEW-POLICY.es.md) | [العربية](RELEASE-REVIEW-POLICY.ar.md) | [简体中文](RELEASE-REVIEW-POLICY.zh-Hans.md) | [繁體中文](RELEASE-REVIEW-POLICY.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](RELEASE-REVIEW-POLICY.md) · 2026-10-29

外部の独立した暗号・鍵管理監査は任意で、未実施です。内部セキュリティレビュー、既知不具合修正、宣言したOS／成果物の検証、ライセンス義務、非公開報告窓口、明示的な公開判断は必要なままです。自動試験や保守者レビューを外部監査と表現しません。

## 必須の契約・注意

プレリリースで製品利用推奨は未実施です。外部監査は任意・未実施で、内部レビュー・既知不具合修正・技術検証・依存ライセンス義務・非公開報告窓口は必要です。ソース公開と正式配布を別判定にします。

## 共通の実行例・図（原文）

```mermaid
flowchart LR
 A[Internal review and defect remediation] --> B[Platform and artifact acceptance]
 B --> C[License and distribution checks]
 C --> D[Explicit release decision]
 E[Optional external audit] -.findings.-> A
 classDef required fill:#dcfce7,color:#111827
 classDef optional fill:#dbeafe,color:#111827
 class A,B,C,D required
 class E optional
```


## 関連資料

- [公開・製品利用の完了条件](RELEASE-GATES.ja.md)
- [検証範囲と未確認事項](VALIDATION.ja.md)
