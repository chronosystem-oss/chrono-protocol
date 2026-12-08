# 文档盘点与翻译维护

<!-- doc-languages:start -->
[English](DOCUMENTATION.md) | [日本語](DOCUMENTATION.ja.md) | [Français](DOCUMENTATION.fr.md) | [Español](DOCUMENTATION.es.md) | [العربية](DOCUMENTATION.ar.md) | **简体中文** | [繁體中文](DOCUMENTATION.zh-Hant.md)

[文档目录](README.zh-Hans.md)
<!-- doc-languages:end -->

> 此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。

[英文正本](DOCUMENTATION.md) · 2026-12-08

英文为详细技术正本，locale与SafeTap一致：en／ja／fr／es／ar／zh-Hans／zh-Hant。分别支持两种中文字形；阿拉伯语正文RTL、代码LTR。语言、国家与时区不同。

保留并修订已有完整日文指南。新增语言版为保留必要契约的语义简明版，不是所有历史表逐行完整翻译。代码、命令、图保持原样，详细历史链接英文。未进行独立母语编辑审校。

编辑catalog后重新生成，检查源码哈希、语言覆盖、链接、代码一致及公开抽取。不改LICENSE、上游原文、机器证据或fixture。纯文档改动不重跑密码／实机／性能测试，文档工作不代表允许push或公开。

AI助手配置／指令仅在本地保留、忽略且不纳入Git管理，即使误加公开清单也会拒绝抽取。检查AI名义的作者／署名，保留普通标识符及上游版权原文。

## 共用运行示例与图（原文）

```mermaid
flowchart LR
 A[README] --> B[Locale index]
 B --> C[First conversation / examples]
 C --> D[Usage / platform contracts]
 D --> E[Scoped verification]
 E --> F[Security / licenses / release gates]
 classDef entry fill:#dbeafe,color:#111827
 classDef contract fill:#dcfce7,color:#111827
 class A,B,C entry
 class D,E,F contract
```

```sh
python3 scripts/localize_docs.py
python3 scripts/localize_docs.py --check
python3 scripts/check_docs.py
python3 scripts/check_source_hygiene.py
python3 -m unittest discover -s scripts/tests -p 'test_documentation.py' -v
python3 -m unittest discover -s scripts/tests -p 'test_public_source_export.py' -v
python3 scripts/verify_extraction.py
python3 scripts/export_public_source.py
```

