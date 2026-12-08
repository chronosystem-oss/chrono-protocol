# 驗證範圍

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](VALIDATION.md) · 2026-10-29

證據包括host/Linux、C靜態／動態及C++、有限畸形輸入、FIFO拒絕和虛擬OS間MLS／媒體雙向交換。也驗證了兩台隔離iPhone以及arm64 Android API 26/35（含16KiB頁核心）。Rust 1.99.1套件與學習範例有獨立虛擬裝置記錄。

iOS 17只是建置下限，執行尚未驗證。不是所有裝置、工作設定檔、Push、Files、鎖定或真實金鑰復原的完整涵蓋。歷史掃描匹配弱點0項、停止維護警告RUSTSEC-2026-0173一項，不保證目前安全性。僅修改文件無需重跑密碼與實機測試。

最終限定檢查修正了簽章期間manifest替換、封裝混入本機設定、Web讀取失敗／頁面復原、Android測試輸入與清理界限。針對改動做重現與回歸，不重跑未變的密碼／實機效能測試。散布包含7種locale的README，跨文件連結指向未來對應原始碼標籤，不宣稱URL已公開。

## 必要契約與注意事項

結果僅適用記錄的輸入、版本、工具和環境。重用相同條件成功證據，僅重測變更、失敗或缺少證明的最小範圍。不將原失敗改寫成功，純文件變更不重測密碼／實機／效能。

## 相關文件

- [基準測試與測量界限](BENCHMARKS.zh-Hant.md)
- [重現主機驗證](REPRODUCE-ACCEPTANCE.zh-Hant.md)
- [重現行動端驗證](REPRODUCE-MOBILE.zh-Hant.md)
- [Apple實機限定驗證](PHYSICAL-ACCEPTANCE.zh-Hant.md)
- [套件與散布簽章](PACKAGES.zh-Hant.md)
- [`FINAL-REVIEW-20261029.json`](../provenance/FINAL-REVIEW-20261029.json)
