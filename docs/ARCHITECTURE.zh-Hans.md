# 架构与所有权

<!-- doc-languages:start -->
[English](ARCHITECTURE.md) | [日本語](ARCHITECTURE.ja.md) | [Français](ARCHITECTURE.fr.md) | [Español](ARCHITECTURE.es.md) | [العربية](ARCHITECTURE.ar.md) | **简体中文** | [繁體中文](ARCHITECTURE.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](ARCHITECTURE.md) · 2026-12-08

应用负责UI、按所有者隔离的DB、认证中继及设备密钥保管。Swift／Java／Worker适配层调用共享Rust protocol／MLS／media，不复制密码实现。

原生分配安全不代替身份认证、授权、存储或密钥保管。保持签名、上下文绑定、持久去重及世代隔离。保留上游补丁与源码哈希；独立SDK存在不代表SafeTap已采用。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

## 共用运行示例与图（原文）

```mermaid
flowchart LR
 A[Application UI and owner-scoped DB] --> B[Swift / Java / Worker adapter]
 B --> C[Rust protocol / MLS / media]
 A --> D[Authenticated relay and transport]
 E[Platform key custody] --> B
 classDef app fill:#dbeafe,color:#111827
 classDef core fill:#dcfce7,color:#111827
 class A,B,D,E app
 class C core
```


## 相关文档

- [使用与责任划分](USAGE.zh-Hans.md)
- [`SOURCE-MANIFEST.json`](../provenance/SOURCE-MANIFEST.json)
- [目录与公开边界](LAYOUT.zh-Hans.md)
