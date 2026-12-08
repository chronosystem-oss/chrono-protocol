# 安全政策

<!-- doc-languages:start -->
[English](SECURITY.md) | [日本語](SECURITY.ja.md) | [Français](SECURITY.fr.md) | [Español](SECURITY.es.md) | [العربية](SECURITY.ar.md) | [简体中文](SECURITY.zh-Hans.md) | **繁體中文**

[文件目錄](docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](SECURITY.md) · 2026-12-08

沒有支援正式使用的穩定版本。外部稽核為選擇性且未實施；內部審查、修正與技術驗收仍必要。請透過GitHub私密弱點回報（Security分頁的「Report a vulnerability」）私下回報弱點。儲存庫公開時即啟用該管道，並在宣布前以測試回報驗證；回應政策已於2026-12-08核准。勿向公開issue提交真實金鑰、明文、個人資訊或利用細節。

BrowserVault驗證儲存列並檢查世代／CAS，不驗證呼叫者。owner必須來自驗證註冊而非URL。不可匯出CryptoKey不是硬體隔離，也不能抵禦XSS、同源惡意程式碼或完整profile遭竊。外部金鑰、解鎖／復原及獨立防回復錨點是另行責任。帳號變更時使handle及延遲UI回應失效。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

預發行且未推薦正式採用。外部稽核為選擇性／未實施，內部審查、缺陷修正、技術驗收、相依授權義務和私密回報管道仍必要。原始碼公開與正式散布分別判定。

## 相關文件

- [發行審查政策](docs/RELEASE-REVIEW-POLICY.zh-Hant.md)
- [發布準備步驟](release/SETUP.zh-Hant.md)
