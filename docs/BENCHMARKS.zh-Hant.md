# 基準測試與測量界限

<!-- doc-languages:start -->
[English](BENCHMARKS.md) | [日本語](BENCHMARKS.ja.md) | [Français](BENCHMARKS.fr.md) | [Español](BENCHMARKS.es.md) | [العربية](BENCHMARKS.ar.md) | [简体中文](BENCHMARKS.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](BENCHMARKS.md) · 2026-10-29

過去一次主機Release測量將100,177,920B加密用時0.590s、解密0.558s，加密峰值RSS為4,456,448B（4.25MiB）。條件為Rust1.98.1、libsodium 1.0.22及SDK抽取前路徑。結果有前景，但不保證目前候選版效能。

另一個SafeTap實機10萬項測試：export區間645.5→496.0s、restore 705.0→497.1s。建立加匯出總階段1150.3s、還原加全比對1011.0s、清理543.9s，不能與區間時間混淆。使用原產品函式庫與微小虛構圖片，明文封存26147306B；不是5GB媒體或10萬MLS網路投遞。

舊測試超過1GiB上限而停止；最終測試在相同記憶體上限內通過。階段預算改為1800/1800/600s，預算變化不是速度提升。RSS是程序生命週期峰值，不等於純加密配置或OS footprint。單次測試不能推論p50/p95、快於libsignal/LINE或適用所有裝置。

## 必要契約與注意事項

結果僅適用記錄的輸入、版本、工具和環境。重用相同條件成功證據，僅重測變更、失敗或缺少證明的最小範圍。不將原失敗改寫成功，純文件變更不重測密碼／實機／效能。

## 相關文件

- [`host-stream-exploratory-20261025.json`](benchmarks/host-stream-exploratory-20261025.json)
- [`native-memory-20261028.json`](benchmarks/native-memory-20261028.json)
- [驗證範圍](VALIDATION.zh-Hant.md)
- [`summary.json`](benchmarks/application-history-20261029/summary.json)
- [`before.json`](benchmarks/application-history-20261029/before.json)
- [重現主機驗證](REPRODUCE-ACCEPTANCE.zh-Hant.md)
- [Apple實機限定驗證](PHYSICAL-ACCEPTANCE.zh-Hant.md)
