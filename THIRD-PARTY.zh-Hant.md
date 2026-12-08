# 第三方相依與通知

<!-- doc-languages:start -->
[English](THIRD-PARTY.md) | [日本語](THIRD-PARTY.ja.md) | [Français](THIRD-PARTY.fr.md) | [Español](THIRD-PARTY.es.md) | [العربية](THIRD-PARTY.ar.md) | [简体中文](THIRD-PARTY.zh-Hans.md) | **繁體中文**

[文件目錄](docs/README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](THIRD-PARTY.md) · 2026-10-29

保留OpenMLS provider／credential／storage、ed25519-dalek、curve25519-dalek的vendor授權和修補依據。Cargo.lock版本不能單獨識別修改原始碼，應查manifest雜湊。sodium 1.0.22從簽章原始碼另行建置。

歷史Cargo199清單為保守集合；Rust std／compiler-builtins、NDK runtime、Web JS相依為不同圖。Web同捆libsodium-wrappers-sumo／libsodium-sumo0.8.4及ISC原文，驗證runtime1.0.22。收集全部通知不代表適用性獲批准。不翻譯或覆寫上游與法律原文。

## 必要契約與注意事項

保留英文LICENSE及上游法律／版權原文。翻譯為說明，不將相依套件重新授權為MIT，不省略法律義務或原始碼提供。自動收集通知不代表適用條件已批准。

## 相關文件

- [`notice-inventory.json`](provenance/notice-inventory.json)
- [`manifest.json`](notices/runtime/manifest.json)
- [`MPL-2.0.txt`](notices/MPL-2.0.txt)
- [散布通知與原始碼提供](docs/DISTRIBUTION-NOTICES.zh-Hant.md)
- [驗證範圍](docs/VALIDATION.zh-Hant.md)
- [套件與散布簽章](docs/PACKAGES.zh-Hant.md)
