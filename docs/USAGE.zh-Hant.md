# 使用與責任劃分

<!-- doc-languages:start -->
[English](USAGE.md) | [日本語](USAGE.ja.md) | [Français](USAGE.fr.md) | [Español](USAGE.es.md) | [العربية](USAGE.ar.md) | [简体中文](USAGE.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](USAGE.md) · 2026-12-12

SDK提供MLS的KeyPackage/Welcome、綁定上下文的訊息、驗證附件串流、歷史編解碼與分階段還原。不提供任意群組策略或完整伺服器、Push、檢舉UI。Web支援Worker內MLS、最大10MiB的STMEDIA1附件和加密IndexedDB，尚無封存API。

UI讀取並訂閱依擁有者隔離的本機資料庫。worker產生暫時結果，資料庫驗證預期revision並原子提交state/outbox/history後才能傳送。接收時先驗證解密，再儲存state/dedup/history，之後更新UI和傳送ACK。衝突後重新讀取並計算。

同步原生操作不得在UI執行緒執行。遵守回呼壽命與借用緩衝區契約，不從回呼擲出例外或重入原生程式碼。還原暫存區在完成驗證、結構檢查及原子啟用前必須不可見。

未使用的KeyPackage私鑰不會自動刪除，請用`inspect_key_packages`列出並用`discard_key_packages`刪除。隱藏發送者時，用`sealed_key_rotate`、`sealed_key_verify`、`seal_envelope`、`open_envelope`把MLS訊息裝入信封；保留最多3個過去epoch的金鑰，每個自變為過去起保留7天（依裝置時鐘）。每次寫入狀態的操作都會先刪除較舊的，即使沒有Commit；目前的epoch永不刪除。此規則之前寫入的狀態中的過去epoch會在下一次操作時刪除。打開信封後，`wire_routing` 會傳回用於選擇群組的未認證 binding，之後由 `receive_bound` 認證。`receive_bound` 回應中的 `epoch` 是處理後群組的目前epoch；在Commit之後讀取過去epoch的信封時，它大於信封的epoch。`sealed_key_rotate`接收16位元組的收件匣，並另外傳回新的32位元組存取金鑰（`secret`，不保存）；身分金鑰的簽章同時涵蓋收件匣、存取金鑰和信封金鑰，由`sealed_key_verify`一併驗證。按發送者限制次數時，用`sealed_token_request`盲化1〜20個Privacy Pass權杖（RFC 9578的0x0002；發行者金鑰最多2個，僅限2048位元的SHA-384 RSASSA-PSS），再用`sealed_token_finalize`把發行者的盲簽章變成已驗證的權杖。盲化狀態（`secret`）請保留在裝置上直到finalize。用於檢舉：`send_bound`的正文帶有發送者identity金鑰的簽章（含隱藏正文的commitment），`receive_bound`驗證後傳回`report_nonce`和`report_signature`。舊版本的接收者會拒絕這類訊息。`send_bound_attachments`和`send_bound_control`不帶標籤，`receive_bound`也接受不帶標籤的文字；以信封接收文字的應用程式（中繼伺服器不保留投遞紀錄）應隔離沒有附件且沒有`report_nonce`和`report_signature`的信封文字。信封金鑰只保護外層：之後取得目前或保留的上一個信封私鑰的人，可以打開該金鑰使用期間截獲的信封，並讀取其中標明雙方credential（即傳送者）、對話、群組和訊息ID的路由binding；正文仍需要MLS群組的秘密。若每30天輪換金鑰，這個窗口最長約60天。

回傳的狀態使用精簡編碼；先前的JSON狀態仍可讀取。為避免讀寫所有對話，以`state_split`轉換一次，將核心、KeyPackage庫存與每個群組分別存為加密列；用容器（`STMLSPT1`）只傳入核心與操作所需的部分，在同一交易中寫入所有回傳的部分並刪除回傳的群組ID；缺少部分時以失敗關閉。單台裝置最多可持有2,048個群組（1.39.0之前為256個）；整體狀態在數百個群組後達到32 MiB上限。`group_inspect`（1.39.0）僅憑核心與該群組的部分讀取一個雙人群組的epoch與未決Commit。

自1.2.0起，狀態中的OpenMLS值以二進位形式儲存；1.2.0可讀取舊版本寫入的狀態，但舊版本無法讀取1.2.0寫入的狀態（其原生API回傳status 8），切勿將狀態交回舊版本的函式庫。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

同步回傳前保持輸入緩衝，只釋放原始完整result一次，不單獨釋放子緩衝。Swift／JVM／JS／GC管理副本不保證徹底清除。

附件預期digest、key、binding與長度來自驗證manifest，不取自不可信檔案。完整驗證、FINAL、長度、EOF檢查前不公開明文，取消／失敗不輸出部分結果。

native異常終止可能在目標的私有父目錄留下含明文的`.st-e2ee-<32位小寫hex>.partial`。隨機stage名稱是SDK內部資訊，不向宿主回傳，不能逐檔對應journal資料列。清理必須對整個實體目錄加排他屏障，阻止新操作，並確認所有owner、程序、擴充及worker在該目錄的活躍操作均為0，保持排他直到清理結束；無法確認則延後。不得掃描共用目錄或只憑檔名刪除。最終目標與DB採納的journal核對應獨立執行。archive/roster ID是不透明邏輯識別，不可直接拼接為路徑。Web Blob API不提供native清理介面。清理僅用unlink；禁止覆寫、截斷或shred，因為stage可能透過硬連結與已發布目標共用inode。不跟隨符號連結地確認一般檔案類型，使用相對於持有的父目錄FD的unlinkat，禁止遞迴刪除。

## 共用執行範例與圖（原文）

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

```mermaid
sequenceDiagram
 participant UI
 participant DB as Owner-scoped local DB
 participant Worker as Native worker
 participant Relay as Authenticated relay
 UI->>DB: Read history and subscribe
 DB->>Worker: Current state + expected revision + bound operation
 Worker-->>DB: Provisional next state and ciphertext
 DB->>DB: Atomically CAS state + outbox + history
 DB-->>UI: Publish committed local change
 DB->>Relay: Deliver committed outbox item
 Relay-->>DB: Receive authenticated envelope
 DB->>Worker: Validate/decrypt using current state
 Worker-->>DB: Provisional result
 DB->>DB: Atomically CAS state + dedup + history
 DB-->>UI: Publish after commit
 DB->>Relay: ACK after durable acceptance
```


## 相關文件

- [架構與所有權](ARCHITECTURE.zh-Hant.md)
- [安全政策](../SECURITY.zh-Hant.md)
- [第三方相依與通知](../THIRD-PARTY.zh-Hant.md)
- [重現主機驗證](REPRODUCE-ACCEPTANCE.zh-Hant.md)
- [整合Apple函式庫](APPLE-CANDIDATE.zh-Hant.md)
- [重現行動端驗證](REPRODUCE-MOBILE.zh-Hant.md)
- [`apple_module_smoke.swift`](../tests/apple_module_smoke.swift)
- [`Conversation.swift`](../tests/apple-device/Conversation.swift)
- [Android JNI契約](ANDROID-BINDING.zh-Hant.md)
- [`NativeBridgeProbe.java`](../tests/android/jp/co/chrono/protocol/NativeBridgeProbe.java)
- [`safetap_mls.h`](../core/e2ee-mls/ffi/include/safetap_mls.h)
- [`safetap_e2ee_media.h`](../core/e2ee-media/include/safetap_e2ee_media.h)
- [`c_abi_smoke.c`](../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../tests/cpp_abi_smoke.cpp)
- [基準測試與測量界限](BENCHMARKS.zh-Hant.md)
- [發布與正式採用條件](RELEASE-GATES.zh-Hant.md)
- [套件與散布簽章](PACKAGES.zh-Hant.md)
