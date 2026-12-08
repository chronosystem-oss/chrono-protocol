# 範例驗證記錄

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | [简体中文](VALIDATION.zh-Hans.md) | **繁體中文**

[文件目錄](../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](VALIDATION.md) · 2026-10-29

2026-10-29通過：iOS 26.5 arm64模擬器UI測試1項無失敗；Android API 36專用模擬器實際使用AAR、APK簽章／16KiB對齊及兩次點擊；Chromium兩次點擊。公開擷取8項測試通過。無實機、真實帳號、中繼、部署或push。

修正了Java重複helper、x86_64請求、Web套件父目錄誤選、Android系統列重疊、重試舊成功誤判、iOS啟動尺寸裁切及未安裝應用查詢失敗。原始失敗記錄私有，最終日誌SHA256保留於英文參考。翻譯不是新的實機／密碼／效能認證。

2026-11-07：新增安全碼／通話金鑰／金鑰更新／三人群組按鈕。Web與iOS（專用iOS26.5模擬器，UI測試2項無失敗，並在系統日誌確認步驟行）通過。Android建置與APK簽章通過，並在專用API31模擬器上兩個按鈕各按兩次、在logcat確認步驟行，通過。新建的API36.1／37模擬器起初啟動時卡住，原因是連線共享的netsim；關閉UWB與WiFi封包轉送後可啟動，並在API36與API37上也通過。2026-11-08在三個範例中加入第五步「未使用的KeyPackage」（列出、刪除；針對已刪除KeyPackage的Welcome被拒絕），並在Web、iOS（專用iOS26.5模擬器）與Android（專用API36.1模擬器）上通過。同日加入第六步「密封信封」（隱藏發送者），並在Web、iOS（專用iOS26.5模擬器）與Android（專用API36.1模擬器）上通過。同日，信封金鑰的簽章改為同時涵蓋收件匣和存取金鑰（`f7fee8c`），並相應調整了第六步；Web通過。2026-11-11用與HEAD（`5b32289`）程式碼相同的SDK重新執行三個範例：iOS（專用iOS26.5模擬器，UI測試2個、失敗0）與Android（專用API36.1模擬器，`check.py`通過；第2、3次在加密之前因`uiautomator`失敗）均通過，補上了未執行的缺口。Web在HEAD上wasm建置失敗（`9ce203b`過去epoch變更，E0308），修正（`7fbe152`）後重建，`check.mjs`與`packages/web`測試通過。

## 必要契約與注意事項

結果僅適用記錄的輸入、版本、工具和環境。重用相同條件成功證據，僅重測變更、失敗或缺少證明的最小範圍。不將原失敗改寫成功，純文件變更不重測密碼／實機／效能。
