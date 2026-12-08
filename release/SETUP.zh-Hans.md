# 发布准备步骤

<!-- doc-languages:start -->
[English](SETUP.md) | [日本語](SETUP.ja.md) | [Français](SETUP.fr.md) | [Español](SETUP.es.md) | [العربية](SETUP.ar.md) | **简体中文** | [繁體中文](SETUP.zh-Hant.md)

[文档目录](../docs/README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](SETUP.md) · 2026-12-08

目标仓库为`chronosystem-oss/chrono-protocol`，npm名称为`@chronosystem-oss/chrono-protocol`。创建仓库并不代表已验证维护者权限、私密漏洞报告、npm/OIDC、Maven命名空间或正式签名身份。公开需要所有者另行明确决定。源码公开需要步骤1–3、步骤7的源码部分与步骤8；步骤4–6仅用于软件包。漏洞报告渠道：先以私有方式创建仓库并检查内容，切换为公开后立即通过仓库API启用（也可在组织中为新公开仓库默认启用），公开后检查设置并提交测试报告，之后再宣布。

从抽取源码建立新的公开历史，不能推送私有Git历史。完善2FA、备用维护者、公钥固定、轮换／吊销。5个工作日内确认收件是2026-12-08批准的目标，不是SLA。`prepare_release.py`仅生成本地审阅物，不push、签名或发布。核查SPM根manifest及真实校验和，正式签名后重新生成。公开的commit同时更新RELEASE-GATES与`release/targets.json`。

## 必要契约与注意事项

预发行且未推荐生产。外部审计可选／未实施，内部审查、缺陷修复、技术验收、依赖许可义务和私密报告渠道仍必要。源码公开与正式分发分别判定。

校验预期版本与精确文件清单，通过独立于产物的可信渠道固定公钥。checksum与发布者签名不同；一次性／ad-hoc签名不是正式签名。不把私钥、证书或token加入源码。

## 共用运行示例与图（原文）

```sh
python3 scripts/prepare_release.py --version 1.0.0-rc.1
```


## 相关文档

- [发布与生产准入条件](../docs/RELEASE-GATES.zh-Hans.md)
