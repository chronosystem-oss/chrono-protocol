# 發行審查政策

<!-- doc-languages:start -->
[English](RELEASE-REVIEW-POLICY.md) | [日本語](RELEASE-REVIEW-POLICY.ja.md) | [Français](RELEASE-REVIEW-POLICY.fr.md) | [Español](RELEASE-REVIEW-POLICY.es.md) | [العربية](RELEASE-REVIEW-POLICY.ar.md) | [简体中文](RELEASE-REVIEW-POLICY.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](RELEASE-REVIEW-POLICY.md) · 2026-10-29

獨立外部密碼與金鑰管理稽核為選擇性、未執行。內部安全審查、缺陷修正、宣告OS／產物的驗收、授權義務、私密回報管道和明確發布決定仍為必要。不得將自動測試或維護者審查稱為外部稽核。

## 必要契約與注意事項

預發行且未推薦正式採用。外部稽核為選擇性／未實施，內部審查、缺陷修正、技術驗收、相依授權義務和私密回報管道仍必要。原始碼公開與正式散布分別判定。

## 共用執行範例與圖（原文）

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


## 相關文件

- [發布與正式採用條件](RELEASE-GATES.zh-Hant.md)
- [驗證範圍](VALIDATION.zh-Hant.md)
