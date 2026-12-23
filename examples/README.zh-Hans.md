# 学习示例

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-12-23

可运行的iOS SwiftUI、Android Java、Web Worker示例。创建Alice／Bob身份，直接固定公钥，交换KeyPackage／Welcome，只传密文，解密并验证加密回复与篡改拒绝。画面只显示固定状态，不输出秘密。

双方同一进程，state仅在内存。每次重新运行创建新session并阻止并发点击。无真实中继、认证、持久session、Push、附件选择或backup。产品需另行实现原子持久化。生成物与一次性debug密钥在忽略的.cache，不进入源码抽取或公开。

第二个按钮“Run security features”验证安全码与QR、exporter生成的通话密钥、密钥更新（epoch 1→2）、三人群组与被移除成员的隔离，、未使用KeyPackage的清理（列出、删除；针对已删除KeyPackage的Welcome会被拒绝），以及密封信封（为Grace的收件箱封装MLS消息，其他收件箱无法打开，较新的Commit之后仍可读取）；每一步在画面和系统日志输出一行不含秘密的固定文字。

命令行示例`large_group`将1万人放入一个roster群组，并检查抽取的20名成员的加入、解密与密钥一致。只有该示例提高上限；库与软件包的上限为1,000人。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

## 共用运行示例与图（原文）

```sh
cargo run --release --locked --manifest-path core/e2ee-mls/Cargo.toml \
  --features large-roster --example large_group
```


## 相关文档

- [`README.ja.md`](README.ja.md)
- [运行iOS示例](ios/README.zh-Hans.md)
- [运行Android示例](android/README.zh-Hans.md)
- [运行Web示例](web/README.zh-Hans.md)
- [使用与责任划分](../docs/USAGE.zh-Hans.md)
- [Web/WASM与加密存储接口](../packages/web/README.zh-Hans.md)
