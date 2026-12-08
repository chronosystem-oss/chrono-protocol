# 运行iOS示例

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](../../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-10-29

需要Apple Silicon、完整Xcode、XcodeGen和包含已验证XCFramework的生成SPM。调整project.yml的package路径后生成工程，不假定公开SPM URL。限定arm64，最低iOS17不等于验证所有版本。

专用模拟器点击Run encrypted conversation验证消息、回复和篡改拒绝。DemoUITests点击两次，确认新session与画面并保留截图。不嵌入公司签名／team，仅模拟器签名。

## 共用运行示例与图（原文）

```sh
cd examples/ios
xcodegen generate
xcodebuild -project ChronoProtocolDemo.xcodeproj -scheme ChronoProtocolDemo \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath ../../.cache/examples-ios CODE_SIGNING_ALLOWED=NO build
open ChronoProtocolDemo.xcodeproj
```


## 相关文档

- [软件包与分发签名](../../docs/PACKAGES.zh-Hans.md)
