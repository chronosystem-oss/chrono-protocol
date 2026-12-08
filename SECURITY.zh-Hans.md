# 安全政策

<!-- doc-languages:start -->
[English](SECURITY.md) | [日本語](SECURITY.ja.md) | [Français](SECURITY.fr.md) | [Español](SECURITY.es.md) | [العربية](SECURITY.ar.md) | **简体中文** | [繁體中文](SECURITY.zh-Hant.md)

[文档目录](docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](SECURITY.md) · 2026-12-08

没有支持生产使用的正式版本。外部审计可选且未实施；内部审查、修复与技术验收仍必要。请通过GitHub私密漏洞报告（Security标签页的“Report a vulnerability”）私下报告漏洞。仓库公开时即启用该渠道，并在宣布前以测试报告验证；响应政策已于2026-12-08批准。勿向公开issue提交真实密钥、明文、个人信息或利用细节。

BrowserVault认证存储行并检查世代／CAS，不认证调用者。owner必须来自认证注册而非URL。不可导出CryptoKey不是硬件隔离，也不能抵御XSS、同源恶意代码或完整profile被窃。外部密钥、解锁／恢复及独立防回滚锚点是另行责任。账户变化时使handle及延迟UI响应失效。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

预发行且未推荐生产。外部审计可选／未实施，内部审查、缺陷修复、技术验收、依赖许可义务和私密报告渠道仍必要。源码公开与正式分发分别判定。

## 相关文档

- [发行审查政策](docs/RELEASE-REVIEW-POLICY.zh-Hans.md)
- [发布准备步骤](release/SETUP.zh-Hans.md)
