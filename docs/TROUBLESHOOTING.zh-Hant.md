# 整合問答與疑難排解

<!-- doc-languages:start -->
[English](TROUBLESHOOTING.md) | [日本語](TROUBLESHOOTING.ja.md) | [Français](TROUBLESHOOTING.fr.md) | [Español](TROUBLESHOOTING.es.md) | [العربية](TROUBLESHOOTING.ar.md) | [简体中文](TROUBLESHOOTING.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](TROUBLESHOOTING.md) · 2026-10-29

SPM缺Artifacts：準備產生的本機套件。x86_64連結錯誤：用arm64模擬器。AAR雜湊不符：停止，不要將不可信下載附帶值覆蓋預期值。找不到/sdk/src/index.js：選擇package/子目錄；window拒絕：改用Worker。

空state不是刪除指令。DB commit失敗時不傳送、不顯示明文、不ACK，應重新計算。IndexedDB／金鑰遺失時驗證復原或重新註冊，不靜默重用舊身分。Keychain/Keystore不自動設定。10萬項backup不代表MLS投遞速度。保留失敗證據，只清理驗證過的自有物件。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

## 相關文件

- [第一次加密對話](GETTING-STARTED.zh-Hant.md)
- [Web/WASM與加密儲存介面](../packages/web/README.zh-Hant.md)
- [套件與散布簽章](PACKAGES.zh-Hant.md)
- [安全政策](../SECURITY.zh-Hant.md)
