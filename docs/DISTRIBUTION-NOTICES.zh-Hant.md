# 散布通知與原始碼提供

<!-- doc-languages:start -->
[English](DISTRIBUTION-NOTICES.md) | [日本語](DISTRIBUTION-NOTICES.ja.md) | [Français](DISTRIBUTION-NOTICES.fr.md) | [Español](DISTRIBUTION-NOTICES.es.md) | [العربية](DISTRIBUTION-NOTICES.ar.md) | [简体中文](DISTRIBUTION-NOTICES.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](DISTRIBUTION-NOTICES.md) · 2026-10-29

雜湊驗證Cargo、簽章sodium、Rust std／compiler-builtins、NDK及MPL原文後同捆；不得修改上游法文。檢查規範相對路徑、一般非符號連結檔案及精確清單，拒絕缺少、額外或修改項。APK繼承實際使用AAR的通知。

這些保守集合不是精確連結SBOM或法律適用意見。公開原始碼擷取不等於完整相依原始碼提供；完整offer包含修補Cargo與sodium，並用空Cargo home離線解析。僅新增通知時驗證使用產物與通知，不重跑未變密碼實作。

AI助理設定／指令僅在本機保留、忽略且不納入Git管理，即使誤加公開清單也會拒絕擷取。檢查AI名義的作者／簽章，保留普通識別字及上游版權原文。

## 必要契約與注意事項

保留英文LICENSE及上游法律／版權原文。翻譯為說明，不將相依套件重新授權為MIT，不省略法律義務或原始碼提供。自動收集通知不代表適用條件已批准。

結果僅適用記錄的輸入、版本、工具和環境。重用相同條件成功證據，僅重測變更、失敗或缺少證明的最小範圍。不將原失敗改寫成功，純文件變更不重測密碼／實機／效能。

## 共用執行範例與圖（原文）

```mermaid
flowchart LR
 C[Cargo notice inventory plus sodium] --> A[Apple sidecar]
 O[Own MIT plus references] --> B[Android AAR]
 R[Rust standard library / NDK runtime materials] --> G[Uncollected runtime notices]
 classDef old fill:#fee2e2,stroke:#b91c1c,color:#111827;
 class C,A,O,B,R,G old;
```

```mermaid
flowchart LR
 C[Hash-verified Cargo and sodium texts] --> N[Distribution notice tree]
 R[Hash-verified runtime capsule] --> N
 N --> A[Apple sidecar and complete source offer]
 N --> B[AAR assets then consuming APK assets]
 B --> V[Exact names and bytes plus unchanged native/code evidence]
 classDef fixed fill:#dcfce7,stroke:#15803d,color:#111827;
 class C,R,N,A,B,V fixed;
```

