# 執行Web範例

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

[文件目錄](../../docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](README.md) · 2026-10-29

需要Node22+及本機建置Web套件。傳給serve.mjs的是含src/、wasm/、node_modules/的package/子目錄，不是父目錄。在Chromium開啟localhost並點擊，無需npm發布、CDN或中繼帳號。

每次新建短生命週期Worker，驗證加密／回覆及竄改、重播、錯誤路由拒絕。不將明文或私有state傳送頁面。仍會透過HTTP讀取本機資源。server僅限loopback開發，正式環境使用bundler／HTTPS。check.mjs點擊兩次。

最終限定檢查修正了簽章期間manifest替換、封裝混入本機設定、Web讀取失敗／頁面復原、Android測試輸入與清理界限。針對改動做重現與回歸，不重跑未變的密碼／實機效能測試。散布包含7種locale的README，跨文件連結指向同一版本的原始碼標籤，推送該標籤後即可存取。

## 共用執行範例與圖（原文）

```sh
node examples/web/serve.mjs /path/to/verified-web-package
# Open http://127.0.0.1:8787 in Chromium
```


## 相關文件

- [`build_web_package.py`](../../scripts/build_web_package.py)
