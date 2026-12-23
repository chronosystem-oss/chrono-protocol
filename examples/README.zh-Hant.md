# 學習範例

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-12-23

可執行的iOS SwiftUI、Android Java、Web Worker範例。建立Alice／Bob身分，直接固定公鑰，交換KeyPackage／Welcome，只傳密文，解密並驗證加密回覆與竄改拒絕。畫面只顯示固定狀態，不輸出秘密。

雙方同一程序，state僅在記憶體。每次重新執行建立新session並阻止並行點擊。無真實中繼、驗證、持久session、Push、附件選擇或backup。產品需另行實作原子持久化。產物與一次性debug金鑰在忽略的.cache，不進入原始碼擷取或公開。

第二個按鈕「Run security features」驗證安全碼與QR、exporter產生的通話金鑰、金鑰更新（epoch 1→2）、三人群組與被移除成員的隔離，、未使用KeyPackage的清理（列出、刪除；針對已刪除KeyPackage的Welcome會被拒絕），以及密封信封（為Grace的收件匣封裝MLS訊息，其他收件匣無法開啟，較新的Commit之後仍可讀取）；每一步在畫面和系統日誌輸出一行不含秘密的固定文字。

命令列範例`large_group`將1萬人放入一個roster群組，並檢查抽取的20名成員的加入、解密與金鑰一致。只有該範例提高上限；函式庫與套件的上限為1,000人。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

## 共用執行範例與圖（原文）

```sh
cargo run --release --locked --manifest-path core/e2ee-mls/Cargo.toml \
  --features large-roster --example large_group
```


## 相關文件

- [`README.ja.md`](README.ja.md)
- [執行iOS範例](ios/README.zh-Hant.md)
- [執行Android範例](android/README.zh-Hant.md)
- [執行Web範例](web/README.zh-Hant.md)
- [使用與責任劃分](../docs/USAGE.zh-Hant.md)
- [Web/WASM與加密儲存介面](../packages/web/README.zh-Hant.md)
