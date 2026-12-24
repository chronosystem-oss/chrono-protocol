# Web/WASM與加密儲存介面

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](../../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-10-29

先`initialize`再於專用Worker呼叫`evaluateSeparate`，拒絕window執行。`sealMedia`／`openMedia`使用原生相容STMEDIA1：XChaCha20-Poly1305 secretstream、1MiB區塊、最大10MiB。從驗證manifest取得key32B、binding 65B、長度和SHA256；驗證所有MAC、FINAL、長度、EOF前不回傳明文Blob。無Web archive／backup API。

BrowserVault依owner／generation使用AES-256-GCM和IndexedDB。預設儲存不可匯出CryptoKey；externalKey模式不存該鑰，用金鑰驗證記錄拒絕誤鑰。須AES256、encrypt/decrypt、不可匯出。owner來自驗證註冊。先讀revision再讀state、計算、單次CAS交易儲存state/outbox/history後投遞；ACK後原子刪除outbox。

取消、儲存失敗、衝突保留舊狀態。revoke刪除舊鑰和記錄並保留世代tombstone，是破壞操作而非歷史遷移；close使handle失效。上限record32MiB、commit 64MiB／256項、listIDs 1000項（字典序）、每鑰1000000筆加密記錄。配額、驅逐、復原、金鑰遷移、全DB回復偵測錨點由宿主負責。

這不是抵禦XSS、同源惡意程式碼或整個profile遭竊的硬體隔離。不保證JS／Blob／GC／上游wrapper副本徹底清除。已用Playwright驗證Chromium、Firefox與WebKit引擎，Safari／Firefox正式版與行動瀏覽器待驗證。固定sodium JS 0.8.4／runtime 1.0.22，保留ISC原文。

最終限定檢查修正了簽章期間manifest替換、封裝混入本機設定、Web讀取失敗／頁面復原、Android測試輸入與清理界限。針對改動做重現與回歸，不重跑未變的密碼／實機效能測試。散布包含7種locale的README，跨文件連結指向同一版本的原始碼標籤，推送該標籤後即可存取。

寫入、建鑰、撤銷及ACK刪除必須使用IndexedDB strict耐久性，否則以durability_unavailable拒絕；這不保證防止整個資料庫回滾或裝置遺失。VaultError.code區分revision_conflict、stale_generation/closed、quota_exceeded、storage_error/aborted等。成功取消使用cancelled（名稱AbortError）；開始提交後的遲到取消以實際儲存結果為準，不洩漏全域例外。驗證ACK後，acknowledgeOutbox({expectedRevision, ids, signal})可原子刪除1至256個不重複ID，維持狀態密文、revision、歷史及金鑰使用計數不變，重新加密次數為0。與新狀態提交衝突時須重新讀取並核對；保留commit的deleteOutbox。取消Task或中斷執行緒不會停止同步MLS，宿主須以世代及CAS阻止採納過期結果。

目前Rust原始碼清除bridge輸入輸出、它擁有的傳送Operation（Send / SendBound / SendBoundAttachments / SendBoundControl）本文，以及最後一個參照釋放時的共用儲存位元組。media wrapper清除sodium狀態。存活的snapshot仍保留位元組，不保證清除所有上游MLS或序列化中間副本，也不假設舊隨附WASM已包含這些修正。MLS拒絕用MlsError.status區分，JS參數形狀錯誤為TypeError。外部versionchange或連線關閉後讀寫回傳closed，不會隱含重建DB。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

附件預期digest、key、binding與長度來自驗證manifest，不取自不可信檔案。完整驗證、FINAL、長度、EOF檢查前不公開明文，取消／失敗不輸出部分結果。

native異常終止可能在目標的私有父目錄留下含明文的`.st-e2ee-<32位小寫hex>.partial`。隨機stage名稱是SDK內部資訊，不向宿主回傳，不能逐檔對應journal資料列。清理必須對整個實體目錄加排他屏障，阻止新操作，並確認所有owner、程序、擴充及worker在該目錄的活躍操作均為0，保持排他直到清理結束；無法確認則延後。不得掃描共用目錄或只憑檔名刪除。最終目標與DB採納的journal核對應獨立執行。archive/roster ID是不透明邏輯識別，不可直接拼接為路徑。Web Blob API不提供native清理介面。清理僅用unlink；禁止覆寫、截斷或shred，因為stage可能透過硬連結與已發布目標共用inode。不跟隨符號連結地確認一般檔案類型，使用相對於持有的父目錄FD的unlinkat，禁止遞迴刪除。

## 共用執行範例與圖（原文）

```js
import {initialize,evaluateSeparate,BrowserVault} from '@chronosystem-oss/chrono-protocol';
await initialize();
// Authenticate the owner first. unlockedKey is an app-supplied non-extractable
// AES-256-GCM CryptoKey; its unlock/recovery mechanism belongs to the app.
const vault = await BrowserVault.open({owner:'env1.account.device',generation:1,
  externalKey:unlockedKey});
const revision = await vault.revision(); // Capture BEFORE reading/evaluating.
const current = await vault.read('state');
const prepared = evaluateSeparate(requestJSONBytes,current ?? new Uint8Array());
// For a state-transition operation only (read-only operations return empty state):
await vault.commit({expectedRevision:revision,state:prepared.state,
  outbox:[{id:logicalMessageID,bytes:prepared.metadata}],history:[]});
// Only now may the host send the staged outbox data.
```

```sh
wasm-bindgen .cache/package-target/wasm32-unknown-unknown/release/chrono_protocol_web.wasm \
  --target web --out-dir packages/web/wasm
cd packages/web
npm ci --ignore-scripts
npm test
npm run test:types
npm run test:browser
CHRONO_NATIVE_INTEROP=/absolute/path/to/chrono_mls_interop npm run test:native
CHRONO_NATIVE_MEDIA=/absolute/path/to/chrono_media_interop npm run test:media-native
```


## 相關文件

- [使用與責任劃分](../../docs/USAGE.zh-Hant.md)
