# 目录与公开边界

<!-- doc-languages:start -->
[English](LAYOUT.md) | [日本語](LAYOUT.ja.md) | [Français](LAYOUT.fr.md) | [Español](LAYOUT.es.md) | [العربية](LAYOUT.ar.md) | **简体中文** | [繁體中文](LAYOUT.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](LAYOUT.md) · 2026-10-29

`core/`存放共享Rust，`packages/{apple,android,web}`存放适配层，`examples/{ios,android,web}`存放学习示例。测试、向量、脚本与provenance保留可复现证据；保持Cargo workspace和lockfile关系。

内部维护记录、旧目录与Git bundle分别私有管理。不得直接公开当前Git历史；只通过`export_public_source.py`抽取`PUBLICATION.json`精确列出的文件。缓存、密钥、签名应用、个人信息与AGENTS.md不公开。二进制作为发行资产管理，不提交源代码仓库。

AI助手配置／指令仅在本地保留、忽略且不纳入Git管理，即使误加公开清单也会拒绝抽取。检查AI名义的作者／署名，保留普通标识符及上游版权原文。

## 必要契约与注意事项

预发行且未推荐生产。外部审计可选／未实施，内部审查、缺陷修复、技术验收、依赖许可义务和私密报告渠道仍必要。源码公开与正式分发分别判定。

## 共用运行示例与图（原文）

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


## 相关文档

- [发布与生产准入条件](RELEASE-GATES.zh-Hans.md)
- [`LAYOUT-VERIFICATION.json`](../provenance/LAYOUT-VERIFICATION.json)
- [软件包与分发签名](PACKAGES.zh-Hans.md)
- [学习示例](../examples/README.zh-Hans.md)
