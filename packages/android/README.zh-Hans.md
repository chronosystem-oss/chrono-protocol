# Android AAR/Java接口

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

[文档目录](../../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](README.md) · 2026-10-29

JNI/Java限定arm64-v8a、minSdk 26、Java 17，尚无其他ABI或Kotlin协程封装。Gradle使用标准Java/Maven插件，AGP属于应用。校验输入AAR的SHA256、ZIP安全、JNI和通知，并组装当前classes.jar。

本地坐标`jp.co.chrono:chrono-protocol-android:1.0.0-rc.1`，未发布Central。PGP密钥通过外部`CHRONO_MAVEN_SIGNING_KEY`和`CHRONO_MAVEN_SIGNING_PASSWORD`提供。本地未签名测试需显式flag；正式密钥缺失则失败。NativeBridge在UI外调用，空sidecar保持原state。AAR不采用APK签名。

## 必要契约与注意事项

结果为临时值。认证账户／设备与固定对方密钥，检查owner/generation／revision CAS，原子保存加密state/outbox/history后才发送、更新UI或ACK。冲突后重读重算；空state是不替换，不是删除。勿记录秘密或明文，原生操作在UI线程外执行。

同步返回前保持输入缓冲，只释放原始完整result一次，不单独释放子缓冲。Swift／JVM／JS／GC管理副本不保证彻底清除。

校验预期版本与精确文件清单，通过独立于产物的可信渠道固定公钥。checksum与发布者签名不同；一次性／ad-hoc签名不是正式签名。不把私钥、证书或token加入源码。

## 共用运行示例与图（原文）

```sh
gradle -p packages/android publishChronoPublicationToLocalCandidateRepository \
  -PchronoCandidateAar=/absolute/path/to/verified-candidate.aar \
  -PchronoCandidateSHA256=EXPECTED_SHA256 \
  -PchronoUnsignedLocalCandidate=true
```

