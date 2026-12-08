# 验证范围

<!-- doc-languages:start -->
[English](VALIDATION.md) | [日本語](VALIDATION.ja.md) | [Français](VALIDATION.fr.md) | [Español](VALIDATION.es.md) | [العربية](VALIDATION.ar.md) | **简体中文** | [繁體中文](VALIDATION.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](VALIDATION.md) · 2026-10-29

证据包括host/Linux、C静态／动态及C++、有限畸形输入、FIFO拒绝和虚拟OS间MLS／媒体双向交换。还验证了两台隔离iPhone以及arm64 Android API 26/35（含16KiB页内核）。Rust 1.99.1软件包与学习示例有独立虚拟设备记录。

iOS 17只是构建下限，运行尚未验证。不是所有设备、工作资料、Push、Files、锁屏或真实密钥恢复的全覆盖。历史扫描匹配漏洞0项、停维护警告RUSTSEC-2026-0173一项，不保证当前安全性。仅修改文档无需重跑密码与实机测试。

最终限定检查修复了签名期间manifest差替、打包混入本地配置、Web读取失败／页面恢复、Android测试输入与清理边界。针对改动做复现与回归，不重跑未变的密码／实机性能测试。分发包含7种locale的README，跨文档链接指向未来对应源码标签，不声称URL已公开。

## 必要契约与注意事项

结果仅适用记录的输入、版本、工具和环境。复用相同条件成功证据，仅重测变更、失败或缺失证明的最小范围。不把原失败改写成功，纯文档变更不重测密码／实机／性能。

## 相关文档

- [基准测试与测量边界](BENCHMARKS.zh-Hans.md)
- [复现主机验证](REPRODUCE-ACCEPTANCE.zh-Hans.md)
- [复现移动端验证](REPRODUCE-MOBILE.zh-Hans.md)
- [Apple实机限定验证](PHYSICAL-ACCEPTANCE.zh-Hans.md)
- [软件包与分发签名](PACKAGES.zh-Hans.md)
- [`FINAL-REVIEW-20261029.json`](../provenance/FINAL-REVIEW-20261029.json)
