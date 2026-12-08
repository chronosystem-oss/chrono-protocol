# Android JNI契約

<!-- doc-languages:start -->
[English](ANDROID-BINDING.md) | [日本語](ANDROID-BINDING.ja.md) | [Français](ANDROID-BINDING.fr.md) | [Español](ANDROID-BINDING.es.md) | [العربية](ANDROID-BINDING.ar.md) | [简体中文](ANDROID-BINDING.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](ANDROID-BINDING.md) · 2026-10-29

限定arm64-v8a／API 26，Java 17位元碼。上限為metadata128MiB、state 32MiB、archive key 32B、檔案key32B／binding 65B／digest 32B、history06輸入256KiB。同步輪詢AtomicBoolean取消，null表示不取消。清除JNI暫存副本，但不保證JVM/GC副本清除。

Android的`/data/user/<current-user>`別名只解析固定祖先，非可信後綴仍用FD錨定no-follow檢查。FIFO非阻塞開啟後要求一般檔案。manifest固定兩個.so及SHA256，ELF LOAD須16KiB對齊。只安裝新APK，成功後僅清理明確屬於本次試驗的物件。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

同步回傳前保持輸入緩衝，只釋放原始完整result一次，不單獨釋放子緩衝。Swift／JVM／JS／GC管理副本不保證徹底清除。

native異常終止可能在目標的私有父目錄留下含明文的`.st-e2ee-<32位小寫hex>.partial`。隨機stage名稱是SDK內部資訊，不向宿主回傳，不能逐檔對應journal資料列。清理必須對整個實體目錄加排他屏障，阻止新操作，並確認所有owner、程序、擴充及worker在該目錄的活躍操作均為0，保持排他直到清理結束；無法確認則延後。不得掃描共用目錄或只憑檔名刪除。最終目標與DB採納的journal核對應獨立執行。archive/roster ID是不透明邏輯識別，不可直接拼接為路徑。Web Blob API不提供native清理介面。清理僅用unlink；禁止覆寫、截斷或shred，因為stage可能透過硬連結與已發布目標共用inode。不跟隨符號連結地確認一般檔案類型，使用相對於持有的父目錄FD的unlinkat，禁止遞迴刪除。

## 共用執行範例與圖（原文）

```mermaid
flowchart LR
    A[Native executable tests] --> B[Shell-owned private paths]
    B --> C[App sandbox unverified]
    classDef known fill:#d7f0de,color:#102a15
    classDef gap fill:#ffe1d5,color:#512512
    class A,B known
    class C gap
```

```mermaid
flowchart LR
    A[Hash-pinned two native libraries] --> B[Private AAR]
    B --> C[Fresh test-only APK consumes AAR]
    C --> D[Actual ART / JNI / app-private storage]
    D --> E[Result and exact-owned cleanup receipt]
    classDef measured fill:#d7f0de,color:#102a15
    class A,B,C,D,E measured
```


## 相關文件

- [套件與散布簽章](PACKAGES.zh-Hant.md)
- [使用與責任劃分](USAGE.zh-Hant.md)
