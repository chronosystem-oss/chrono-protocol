# 发行审查政策

<!-- doc-languages:start -->
[English](RELEASE-REVIEW-POLICY.md) | [日本語](RELEASE-REVIEW-POLICY.ja.md) | [Français](RELEASE-REVIEW-POLICY.fr.md) | [Español](RELEASE-REVIEW-POLICY.es.md) | [العربية](RELEASE-REVIEW-POLICY.ar.md) | **简体中文** | [繁體中文](RELEASE-REVIEW-POLICY.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](RELEASE-REVIEW-POLICY.md) · 2026-10-29

独立外部密码与密钥管理审计为可选、未执行。内部安全审查、缺陷修复、声明OS／产物的验收、许可证义务、私密报告渠道和明确发布决定仍为必需。不得把自动测试或维护者审查称为外部审计。

## 必要契约与注意事项

预发行且未推荐生产。外部审计可选／未实施，内部审查、缺陷修复、技术验收、依赖许可义务和私密报告渠道仍必要。源码公开与正式分发分别判定。

## 共用运行示例与图（原文）

```mermaid
flowchart LR
 A[Internal review and defect remediation] --> B[Platform and artifact acceptance]
 B --> C[License and distribution checks]
 C --> D[Explicit release decision]
 E[Optional external audit] -.findings.-> A
 classDef required fill:#dcfce7,color:#111827
 classDef optional fill:#dbeafe,color:#111827
 class A,B,C,D required
 class E optional
```


## 相关文档

- [发布与生产准入条件](RELEASE-GATES.zh-Hans.md)
- [验证范围](VALIDATION.zh-Hans.md)
