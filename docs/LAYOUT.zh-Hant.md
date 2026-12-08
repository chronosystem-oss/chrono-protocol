# 目錄與公開界限

<!-- doc-languages:start -->
[English](LAYOUT.md) | [日本語](LAYOUT.ja.md) | [Français](LAYOUT.fr.md) | [Español](LAYOUT.es.md) | [العربية](LAYOUT.ar.md) | [简体中文](LAYOUT.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](LAYOUT.md) · 2026-10-29

`core/`存放共享Rust，`packages/{apple,android,web}`存放介接層，`examples/{ios,android,web}`存放學習範例。測試、向量、腳本與provenance保留可重現證據；保持Cargo workspace和lockfile關係。

內部維護記錄、舊目錄與Git bundle分別私有管理。不得直接公開目前Git歷史；只透過`export_public_source.py`擷取`PUBLICATION.json`精確列出的檔案。快取、金鑰、簽章應用、個人資訊與AGENTS.md不公開。二進位檔作為發行資產管理，不提交原始碼儲存庫。

AI助理設定／指令僅在本機保留、忽略且不納入Git管理，即使誤加公開清單也會拒絕擷取。檢查AI名義的作者／簽章，保留普通識別字及上游版權原文。

## 必要契約與注意事項

預發行且未推薦正式採用。外部稽核為選擇性／未實施，內部審查、缺陷修正、技術驗收、相依授權義務和私密回報管道仍必要。原始碼公開與正式散布分別判定。

## 共用執行範例與圖（原文）

```text
chrono-protocol/
  core/                   Shared Rust components, C ABI and upstream patches
    e2ee-mls/
    e2ee-media/
    e2ee-protocol/
    e2ee-ratchet-contract/
  packages/
    apple/                Swift actor and local Swift Package (SPM)
    android/              JNI/Java adapter, AAR and local Maven package
    web/                  Worker-only MLS/media and encrypted storage
  tests/                  Cross-language/platform consumers and dummy probes
  test-vectors/           Public dummy protocol vectors
  scripts/                Build, package, verification and export tools
  docs/                   Usage, architecture and benchmark guides
  provenance/             Source hashes and notice inventory
  notices/                Preserved upstream legal texts
  PUBLICATION.json        Exact public-source membership
  .cache/                 Ignored generated outputs; never published
```

```sh
python3 scripts/export_public_source.py
```


## 相關文件

- [發布與正式採用條件](RELEASE-GATES.zh-Hant.md)
- [`LAYOUT-VERIFICATION.json`](../provenance/LAYOUT-VERIFICATION.json)
- [套件與散布簽章](PACKAGES.zh-Hant.md)
- [學習範例](../examples/README.zh-Hant.md)
