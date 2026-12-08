# 架構與所有權

<!-- doc-languages:start -->
[English](ARCHITECTURE.md) | [日本語](ARCHITECTURE.ja.md) | [Français](ARCHITECTURE.fr.md) | [Español](ARCHITECTURE.es.md) | [العربية](ARCHITECTURE.ar.md) | [简体中文](ARCHITECTURE.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](ARCHITECTURE.md) · 2026-12-08

應用負責UI、依擁有者隔離的DB、驗證中繼及裝置金鑰保管。Swift／Java／Worker介接層呼叫共享Rust protocol／MLS／media，不複製密碼實作。

原生配置安全不取代身分驗證、授權、儲存或金鑰保管。保持簽章、上下文綁定、持久去重及世代隔離。保留上游修補與原始碼雜湊；獨立SDK存在不代表SafeTap已採用。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

## 共用執行範例與圖（原文）

```mermaid
flowchart LR
 A[Application UI and owner-scoped DB] --> B[Swift / Java / Worker adapter]
 B --> C[Rust protocol / MLS / media]
 A --> D[Authenticated relay and transport]
 E[Platform key custody] --> B
 classDef app fill:#dbeafe,color:#111827
 classDef core fill:#dcfce7,color:#111827
 class A,B,D,E app
 class C core
```


## 相關文件

- [使用與責任劃分](USAGE.zh-Hant.md)
- [`SOURCE-MANIFEST.json`](../provenance/SOURCE-MANIFEST.json)
- [目錄與公開界限](LAYOUT.zh-Hant.md)
