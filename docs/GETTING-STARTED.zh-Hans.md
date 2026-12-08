# 第一次加密会话

<!-- doc-languages:start -->
[English](GETTING-STARTED.md) | [日本語](GETTING-STARTED.ja.md) | [Français](GETTING-STARTED.fr.md) | [Español](GETTING-STARTED.es.md) | [العربية](GETTING-STARTED.ar.md) | **简体中文** | [繁體中文](GETTING-STARTED.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](GETTING-STARTED.md) · 2026-10-29

先从examples选择iOS、Android或Web并准备已验证本地SDK。iOS需要Apple Silicon／Xcode／XcodeGen；Android需要JDK17+／Python 3.9+／Android SDK；Web需要Node22+／生成WASM。不需要真实账户、中继或发布。

直接固定两个新身份的公钥，依次KeyPackage、Welcome、密文传递、解密、回复、拒绝篡改。不要把内存示例采用state的方式直接当作产品持久化；产品须原子保存DB/outbox/history。HTTPS/WSS、授权、密钥管理、恢复、保留政策与通知隐私由应用负责。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

## 共用运行示例与图（原文）

```mermaid
sequenceDiagram
 participant A as Alice (local)
 participant B as Bob (local)
 A->>B: Directly verify public identity pins
 B->>A: Public KeyPackage
 A->>B: Welcome
 A->>A: Prepare next state and encrypted message
 A->>B: Copy ciphertext only (in-memory relay)
 B->>B: Verify binding, decrypt, adopt ephemeral state
 B->>A: Encrypted reply
 A->>A: Verify reply; reject altered ciphertext
```


## 相关文档

- [运行iOS示例](../examples/ios/README.zh-Hans.md)
- [运行Android示例](../examples/android/README.zh-Hans.md)
- [运行Web示例](../examples/web/README.zh-Hans.md)
- [使用与责任划分](USAGE.zh-Hans.md)
- [软件包与分发签名](PACKAGES.zh-Hans.md)
- [安全政策](../SECURITY.zh-Hans.md)
- [许可证范围](../LICENSE-SCOPE.zh-Hans.md)
- [验证范围](VALIDATION.zh-Hans.md)
- [发布与生产准入条件](RELEASE-GATES.zh-Hans.md)
