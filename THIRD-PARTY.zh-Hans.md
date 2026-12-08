# 第三方依赖与通知

<!-- doc-languages:start -->
[English](THIRD-PARTY.md) | [日本語](THIRD-PARTY.ja.md) | [Français](THIRD-PARTY.fr.md) | [Español](THIRD-PARTY.es.md) | [العربية](THIRD-PARTY.ar.md) | **简体中文** | [繁體中文](THIRD-PARTY.zh-Hant.md)

[文档目录](docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](THIRD-PARTY.md) · 2026-10-29

保留OpenMLS provider／credential／storage、ed25519-dalek、curve25519-dalek的vendor许可和补丁依据。Cargo.lock版本不能单独识别修改源码，应查manifest哈希。sodium 1.0.22从签名源码单独构建。

历史Cargo199清单为保守集合；Rust std／compiler-builtins、NDK runtime、Web JS依赖为不同图。Web同捆libsodium-wrappers-sumo／libsodium-sumo0.8.4及ISC原文，验证runtime1.0.22。收集全部通知不代表适用性获批准。不翻译或覆盖上游与法律原文。

## 必要契约与注意事项

保留英文LICENSE及上游法律／版权原文。翻译为说明，不将依赖重新许可为MIT，不省略法律义务或源码提供。自动收集通知不代表适用条件已批准。

## 相关文档

- [`notice-inventory.json`](provenance/notice-inventory.json)
- [`manifest.json`](notices/runtime/manifest.json)
- [`MPL-2.0.txt`](notices/MPL-2.0.txt)
- [分发通知与源码提供](docs/DISTRIBUTION-NOTICES.zh-Hans.md)
- [验证范围](docs/VALIDATION.zh-Hans.md)
- [软件包与分发签名](docs/PACKAGES.zh-Hans.md)
