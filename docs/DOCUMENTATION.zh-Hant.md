# 文件盤點與翻譯維護

<!-- doc-languages:start -->
[English](DOCUMENTATION.md) | [日本語](DOCUMENTATION.ja.md) | [Français](DOCUMENTATION.fr.md) | [Español](DOCUMENTATION.es.md) | [العربية](DOCUMENTATION.ar.md) | [简体中文](DOCUMENTATION.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](DOCUMENTATION.md) · 2026-12-08

英文為詳細技術正本，locale與SafeTap一致：en／ja／fr／es／ar／zh-Hans／zh-Hant。分別支援兩種中文字形；阿拉伯語正文RTL、程式碼LTR。語言、國家與時區不同。

保留並修訂既有完整日文指南。新增語言版為保留必要契約的語義簡明版，不是所有歷史表逐行完整翻譯。程式碼、命令、圖保持原樣，詳細歷史連結英文。未進行獨立母語編輯審校。

編輯catalog後重新產生，檢查原始碼雜湊、語言涵蓋、連結、程式碼一致及公開擷取。不改LICENSE、上游原文、機器證據或fixture。純文件改動不重跑密碼／實機／效能測試，文件工作不代表允許push或公開。

AI助理設定／指令僅在本機保留、忽略且不納入Git管理，即使誤加公開清單也會拒絕擷取。檢查AI名義的作者／簽章，保留普通識別字及上游版權原文。

## 共用執行範例與圖（原文）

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

