# 驗證範圍

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](VALIDATION.md) · 2026-12-23

證據包括host/Linux、C靜態／動態及C++、有限畸形輸入、FIFO拒絕和虛擬OS間MLS／媒體雙向交換。也驗證了兩台隔離iPhone以及arm64 Android API 26/35（含16KiB頁核心）。Rust 1.99.1套件與學習範例有獨立虛擬裝置記錄。

iOS 17只是建置下限，執行尚未驗證。不是所有裝置、工作設定檔、Push、Files、鎖定或真實金鑰復原的完整涵蓋。歷史掃描匹配弱點0項、停止維護警告RUSTSEC-2026-0173一項，不保證目前安全性。僅修改文件無需重跑密碼與實機測試。

最終限定檢查修正了簽章期間manifest替換、封裝混入本機設定、Web讀取失敗／頁面復原、Android測試輸入與清理界限。針對改動做重現與回歸，不重跑未變的密碼／實機效能測試。散布包含7種locale的README，跨文件連結指向同一版本的原始碼標籤，推送該標籤後即可存取。

2026-12-23：通過MLS工作小組官方測試向量14項（16個檔案，套件0x0001至0x0003），並在套件0x0010上與未修改的OpenMLS 0.10.0及mls-rs 0.58.2互通。也在主機上以提高的上限驗證了1萬人roster群組，受邀的9,999名成員全部完成加入、解密並得到相同金鑰。0x0010沒有官方向量；這不是安全性證明或稽核。函式庫與套件的上限為1,000人。

## 必要契約與注意事項

結果僅適用記錄的輸入、版本、工具和環境。重用相同條件成功證據，僅重測變更、失敗或缺少證明的最小範圍。不將原失敗改寫成功，純文件變更不重測密碼／實機／效能。

## 相關文件

- [基準測試與測量界限](BENCHMARKS.zh-Hant.md)
- [`MLS-ALL-MEMBERS-20261223.json`](../provenance/MLS-ALL-MEMBERS-20261223.json)
- [重現主機驗證](REPRODUCE-ACCEPTANCE.zh-Hant.md)
- [重現行動端驗證](REPRODUCE-MOBILE.zh-Hant.md)
- [Apple實機限定驗證](PHYSICAL-ACCEPTANCE.zh-Hant.md)
- [套件與散布簽章](PACKAGES.zh-Hant.md)
- [`MLS-EVIDENCE-1.38.1-20261224.json`](../provenance/MLS-EVIDENCE-1.38.1-20261224.json)
- [`MLS-EVIDENCE-20261224.json`](../provenance/MLS-EVIDENCE-20261224.json)
- [`MLS-EVIDENCE-20261223.json`](../provenance/MLS-EVIDENCE-20261223.json)
- [`FINAL-REVIEW-20261029.json`](../provenance/FINAL-REVIEW-20261029.json)
