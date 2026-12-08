# 分发通知与源码提供

<!-- doc-languages:start -->
[English](DISTRIBUTION-NOTICES.md) | [日本語](DISTRIBUTION-NOTICES.ja.md) | [Français](DISTRIBUTION-NOTICES.fr.md) | [Español](DISTRIBUTION-NOTICES.es.md) | [العربية](DISTRIBUTION-NOTICES.ar.md) | **简体中文** | [繁體中文](DISTRIBUTION-NOTICES.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](DISTRIBUTION-NOTICES.md) · 2026-10-29

哈希验证Cargo、签名sodium、Rust std／compiler-builtins、NDK及MPL原文后同捆；不得修改上游法文。检查规范相对路径、普通非符号链接文件及精确清单，拒绝缺失、额外或修改项。APK继承实际使用AAR的通知。

这些保守集合不是精确链接SBOM或法律适用意见。公开源码抽取不等于完整依赖源码提供；完整offer包含补丁Cargo与sodium，并用空Cargo home离线解析。仅新增通知时验证消费产物与通知，不重跑未变密码实现。

AI助手配置／指令仅在本地保留、忽略且不纳入Git管理，即使误加公开清单也会拒绝抽取。检查AI名义的作者／署名，保留普通标识符及上游版权原文。

## 必要契约与注意事项

保留英文LICENSE及上游法律／版权原文。翻译为说明，不将依赖重新许可为MIT，不省略法律义务或源码提供。自动收集通知不代表适用条件已批准。

结果仅适用记录的输入、版本、工具和环境。复用相同条件成功证据，仅重测变更、失败或缺失证明的最小范围。不把原失败改写成功，纯文档变更不重测密码／实机／性能。

## 共用运行示例与图（原文）

```mermaid
flowchart LR
 C[Cargo notice inventory plus sodium] --> A[Apple sidecar]
 O[Own MIT plus references] --> B[Android AAR]
 R[Rust standard library / NDK runtime materials] --> G[Uncollected runtime notices]
 classDef old fill:#fee2e2,stroke:#b91c1c,color:#111827;
 class C,A,O,B,R,G old;
```

```mermaid
flowchart LR
 C[Hash-verified Cargo and sodium texts] --> N[Distribution notice tree]
 R[Hash-verified runtime capsule] --> N
 N --> A[Apple sidecar and complete source offer]
 N --> B[AAR assets then consuming APK assets]
 B --> V[Exact names and bytes plus unchanged native/code evidence]
 classDef fixed fill:#dcfce7,stroke:#15803d,color:#111827;
 class C,R,N,A,B,V fixed;
```

