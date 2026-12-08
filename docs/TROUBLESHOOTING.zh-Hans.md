# 集成问答与排障

<!-- doc-languages:start -->
[English](TROUBLESHOOTING.md) | [日本語](TROUBLESHOOTING.ja.md) | [Français](TROUBLESHOOTING.fr.md) | [Español](TROUBLESHOOTING.es.md) | [العربية](TROUBLESHOOTING.ar.md) | **简体中文** | [繁體中文](TROUBLESHOOTING.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](TROUBLESHOOTING.md) · 2026-10-29

SPM缺Artifacts：准备生成的本地包。x86_64链接错误：用arm64模拟器。AAR哈希不符：停止，不要将不可信下载附带值覆盖预期值。找不到/sdk/src/index.js：选择package/子目录；window拒绝：改用Worker。

空state不是删除指令。DB commit失败时不发送、不显示明文、不ACK，应重新计算。IndexedDB／密钥丢失时认证恢复或重新注册，不静默重用旧身份。Keychain/Keystore不自动配置。10万项backup不代表MLS投递速度。保留失败证据，只清理验证过的自有对象。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

## 相关文档

- [第一次加密会话](GETTING-STARTED.zh-Hans.md)
- [Web/WASM与加密存储接口](../packages/web/README.zh-Hans.md)
- [软件包与分发签名](PACKAGES.zh-Hans.md)
- [安全政策](../SECURITY.zh-Hans.md)
