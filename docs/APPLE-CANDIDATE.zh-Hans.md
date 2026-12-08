# 集成Apple库

<!-- doc-languages:start -->
[English](APPLE-CANDIDATE.md) | [日本語](APPLE-CANDIDATE.ja.md) | [Français](APPLE-CANDIDATE.fr.md) | [Español](APPLE-CANDIDATE.es.md) | [العربية](APPLE-CANDIDATE.ar.md) | **简体中文** | [繁體中文](APPLE-CANDIDATE.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](APPLE-CANDIDATE.md) · 2026-10-29

ChronoMLS／ChronoMedia XCFramework面向arm64设备和arm64模拟器。头文件使用不同命名空间避免同时集成冲突。比对输入及打包后的库哈希并携带许可通知。

SPM生成、Swift模块／链接验证和授权实机试验分属不同阶段。最低构建17.0不代表iOS17已运行。产物、证书、profile、设备ID不进入源码。Keychain、文件保护、DB原子保存与生命周期由宿主负责。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

校验预期版本与精确文件清单，通过独立于产物的可信渠道固定公钥。checksum与发布者签名不同；一次性／ad-hoc签名不是正式签名。不把私钥、证书或token加入源码。

## 共用运行示例与图（原文）

```sh
python3 scripts/package_apple_candidate.py --device-libraries "$DEVICE_RELEASE"   --simulator-libraries "$SIMULATOR_RELEASE" --notices "$NOTICE_INVENTORY"
python3 scripts/test_apple_modules.py "$CANDIDATE" --simulator "$SIMULATOR_UUID"
```


## 相关文档

- [软件包与分发签名](PACKAGES.zh-Hans.md)
- [复现移动端验证](REPRODUCE-MOBILE.zh-Hans.md)
- [Apple实机限定验证](PHYSICAL-ACCEPTANCE.zh-Hans.md)
- [验证范围](VALIDATION.zh-Hans.md)
