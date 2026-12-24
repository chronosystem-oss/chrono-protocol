# 运行Android示例

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](../../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-10-29

使用JDK17+、Python 3.9+、Android 36／build-tools36.1.0及API26+ arm64模拟器。将独立验证签名的AAR与预期SHA256传给build.py。builder检查边界／通知，以2天有效的一次性debug身份签名并验证16KiB对齐，不安装或发布。

明确serial手动安装至专用模拟器后点击按钮。无网络权限。check.py拒绝实机与既存示例数据，仅新安装、点击两次并删除自己的应用。

最终限定检查修复了签名期间manifest差替、打包混入本地配置、Web读取失败／页面恢复、Android测试输入与清理边界。针对改动做复现与回归，不重跑未变的密码／实机性能测试。分发包含7种locale的README，跨文档链接指向同一版本的源码标签，推送该标签后即可访问。

## 共用运行示例与图（原文）

```sh
export JAVA_HOME=/path/to/jdk
export ANDROID_HOME=/path/to/android-sdk
python3 examples/android/build.py --aar /path/to/verified-sdk.aar --sha256 VERIFIED_SHA256
# Only when ready to use a dedicated emulator; substitute its serial and printed APK:
adb -s EMULATOR_SERIAL install -t /path/to/example.apk
adb -s EMULATOR_SERIAL shell am start -n jp.co.chrono.examples.protocol/jp.co.chrono.examples.DemoActivity
# After inspection, remove only this example:
adb -s EMULATOR_SERIAL uninstall jp.co.chrono.examples.protocol
```

```sh
python3 examples/android/check.py --serial EMULATOR_SERIAL --apk /path/to/example.apk
```


## 相关文档

- [软件包与分发签名](../../docs/PACKAGES.zh-Hans.md)
