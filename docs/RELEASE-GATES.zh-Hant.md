# 發布與正式採用條件

<!-- doc-languages:start -->
[English](RELEASE-GATES.md) | [日本語](RELEASE-GATES.ja.md) | [Français](RELEASE-GATES.fr.md) | [Español](RELEASE-GATES.es.md) | [العربية](RELEASE-GATES.ar.md) | [简体中文](RELEASE-GATES.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](RELEASE-GATES.md) · 2026-12-21

原始碼公開、套件散布與穩定版推薦是三個獨立決定。`prepare_release.py`依據`release/targets.json`中的旗標，分別列出原始碼公開與套件散布尚缺的條件。

原始碼公開需要：確認儲存庫所有權、私密弱點回報管道（隨公開啟用，宣布前以測試回報驗證）、核准回應政策、完成原始碼授權審查，以及擁有者的明確決定。自有程式碼採用MIT；相依套件採用MIT、Apache-2.0、BSD、ISC、MPL-2.0（hpke-rs，未修改）與aws-lc，沒有僅限GPL者。套件散布還需要：npm與Maven Central命名空間、Apple與Maven PGP正式簽章身分、獨立的成品金鑰，以及所含原生執行環境的散布授權審查。技術驗收（iOS 17執行）另行判定。CI僅在本機執行（不使用GitHub Actions）。擁有者已於2026-12-08核准儲存庫所有權確認、回應政策、原始碼授權審查與公開；儲存庫先以私有方式建立並檢查，再切換為公開。弱點回報管道的驗證與套件散布尚未完成。匯出原始碼時不包含現有Git歷史。外部稽核為選擇性且未實施，不免除內部審查。

## 必要契約與注意事項

預發行且未推薦正式採用。外部稽核為選擇性／未實施，內部審查、缺陷修正、技術驗收、相依授權義務和私密回報管道仍必要。原始碼公開與正式散布分別判定。

## 相關文件

- [發布準備步驟](../release/SETUP.zh-Hant.md)
- [套件與散布簽章](PACKAGES.zh-Hant.md)
- [散布通知與原始碼提供](DISTRIBUTION-NOTICES.zh-Hant.md)
- [驗證範圍](VALIDATION.zh-Hant.md)
- [發行審查政策](RELEASE-REVIEW-POLICY.zh-Hant.md)
- [基準測試與測量界限](BENCHMARKS.zh-Hant.md)
- [目錄與公開界限](LAYOUT.zh-Hant.md)
