# 发布与生产准入条件

<!-- doc-languages:start -->
[English](RELEASE-GATES.md) | [日本語](RELEASE-GATES.ja.md) | [Français](RELEASE-GATES.fr.md) | [Español](RELEASE-GATES.es.md) | [العربية](RELEASE-GATES.ar.md) | **简体中文** | [繁體中文](RELEASE-GATES.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](RELEASE-GATES.md) · 2026-12-21

源码公开、软件包分发与稳定版推荐是三个独立决定。`prepare_release.py`根据`release/targets.json`中的标志，分别列出源码公开与软件包分发尚缺的条件。

源码公开需要：确认仓库所有权、私密漏洞报告渠道（随公开启用，宣布前以测试报告验证）、批准响应政策、完成源码许可审查，以及所有者的明确决定。自有代码采用MIT；依赖采用MIT、Apache-2.0、BSD、ISC、MPL-2.0（hpke-rs，未修改）与aws-lc，没有仅限GPL的依赖。软件包分发还需要：npm与Maven Central命名空间、Apple与Maven PGP正式签名身份、独立的制品密钥，以及所含原生运行时的分发许可审查。技术验收（iOS 17运行）另行判定。CI仅在本地运行（不使用GitHub Actions）。所有者已于2026-12-08批准仓库所有权确认、响应政策、源码许可审查与公开；仓库先以私有方式创建并检查，再切换为公开。漏洞报告渠道的验证与软件包分发尚未完成。导出源码时不包含现有Git历史。外部审计可选且未实施，不免除内部审查。

## 必要契约与注意事项

预发行且未推荐生产。外部审计可选／未实施，内部审查、缺陷修复、技术验收、依赖许可义务和私密报告渠道仍必要。源码公开与正式分发分别判定。

## 相关文档

- [发布准备步骤](../release/SETUP.zh-Hans.md)
- [软件包与分发签名](PACKAGES.zh-Hans.md)
- [分发通知与源码提供](DISTRIBUTION-NOTICES.zh-Hans.md)
- [验证范围](VALIDATION.zh-Hans.md)
- [发行审查政策](RELEASE-REVIEW-POLICY.zh-Hans.md)
- [基准测试与测量边界](BENCHMARKS.zh-Hans.md)
- [目录与公开边界](LAYOUT.zh-Hans.md)
