# 第一次加密對話

<!-- doc-languages:start -->
[English](GETTING-STARTED.md) | [日本語](GETTING-STARTED.ja.md) | [Français](GETTING-STARTED.fr.md) | [Español](GETTING-STARTED.es.md) | [العربية](GETTING-STARTED.ar.md) | [简体中文](GETTING-STARTED.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](GETTING-STARTED.md) · 2026-10-29

先從examples選擇iOS、Android或Web並準備已驗證本機SDK。iOS需要Apple Silicon／Xcode／XcodeGen；Android需要JDK17+／Python 3.9+／Android SDK；Web需要Node22+／產生WASM。不需要真實帳號、中繼或發布。

直接固定兩個新身分的公鑰，依序KeyPackage、Welcome、密文傳遞、解密、回覆、拒絕竄改。不要將記憶體範例採用state的方式直接當作產品持久化；產品須原子儲存DB/outbox/history。HTTPS/WSS、授權、金鑰管理、復原、保留政策與通知隱私由應用負責。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

## 共用執行範例與圖（原文）

```mermaid
sequenceDiagram
 participant A as Alice (local)
 participant B as Bob (local)
 A->>B: Directly verify public identity pins
 B->>A: Public KeyPackage
 A->>B: Welcome
 A->>A: Prepare next state and encrypted message
 A->>B: Copy ciphertext only (in-memory relay)
 B->>B: Verify binding, decrypt, adopt ephemeral state
 B->>A: Encrypted reply
 A->>A: Verify reply; reject altered ciphertext
```


## 相關文件

- [執行iOS範例](../examples/ios/README.zh-Hant.md)
- [執行Android範例](../examples/android/README.zh-Hant.md)
- [執行Web範例](../examples/web/README.zh-Hant.md)
- [使用與責任劃分](USAGE.zh-Hant.md)
- [套件與散布簽章](PACKAGES.zh-Hant.md)
- [安全政策](../SECURITY.zh-Hant.md)
- [授權範圍](../LICENSE-SCOPE.zh-Hant.md)
- [驗證範圍](VALIDATION.zh-Hant.md)
- [發布與正式採用條件](RELEASE-GATES.zh-Hant.md)
