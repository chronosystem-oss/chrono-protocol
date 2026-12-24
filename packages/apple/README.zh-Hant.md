# Swift/SPM介面

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](../../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-12-12

支援arm64 iOS 17+及arm64模擬器；不宣告macOS、Intel或公開URL支援。使用`prepare_apple_package.py`產生的套件，不假定原始碼含被忽略的Artifacts二進位檔。

`ChronoProtocol` actor循序呼叫MLS C ABI，公開`evaluate(metadata:state:)`及archive key衍生。其他媒體／封存轉換使用原生ChronoMedia，完整高階封裝尚未提供。請求遵守綁定上下文的JSON契約。空state表示不替換。不自動操作Keychain、網路或復原。

版本為`1.38.1`。SwiftPM發布準備使用原始碼的Git標籤`v1.38.1`；Package.swift沒有套件版本欄位。GitHub release僅包含原始碼，尚未向登錄庫發布套件。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

同步回傳前保持輸入緩衝，只釋放原始完整result一次，不單獨釋放子緩衝。Swift／JVM／JS／GC管理副本不保證徹底清除。

驗證預期版本與精確檔案清單，透過獨立於產物的可信管道固定公鑰。checksum與發布者簽章不同；一次性／ad-hoc簽章不是正式簽章。不將私鑰、憑證或token加入原始碼。

native異常終止可能在目標的私有父目錄留下含明文的`.st-e2ee-<32位小寫hex>.partial`。隨機stage名稱是SDK內部資訊，不向宿主回傳，不能逐檔對應journal資料列。清理必須對整個實體目錄加排他屏障，阻止新操作，並確認所有owner、程序、擴充及worker在該目錄的活躍操作均為0，保持排他直到清理結束；無法確認則延後。不得掃描共用目錄或只憑檔名刪除。最終目標與DB採納的journal核對應獨立執行。archive/roster ID是不透明邏輯識別，不可直接拼接為路徑。Web Blob API不提供native清理介面。清理僅用unlink；禁止覆寫、截斷或shred，因為stage可能透過硬連結與已發布目標共用inode。不跟隨符號連結地確認一般檔案類型，使用相對於持有的父目錄FD的unlinkat，禁止遞迴刪除。

## 共用執行範例與圖（原文）

```swift
import ChronoProtocol
let engine = ChronoProtocol()
let output = try await engine.evaluate(metadata: requestJSON, state: currentState)
```


## 相關文件

- [使用與責任劃分](../../docs/USAGE.zh-Hant.md)
