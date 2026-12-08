# 文書棚卸しと翻訳保守

<!-- doc-languages:start -->
[English](DOCUMENTATION.md) | **日本語** | [Français](DOCUMENTATION.fr.md) | [Español](DOCUMENTATION.es.md) | [العربية](DOCUMENTATION.ar.md) | [简体中文](DOCUMENTATION.zh-Hans.md) | [繁體中文](DOCUMENTATION.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](DOCUMENTATION.md) · 2026-12-08

英語を詳細な技術正本とし、SafeTapと同じen／ja／fr／es／ar／zh-Hans／zh-Hantで案内します。中国語2字体を分け、アラビア語本文はRTL、コードはLTRです。言語と国・タイムゾーンを混同しません。

既存の日本語全文ガイドは保持して修正します。追加の各言語版は必要契約と意味を揃えた簡潔版で、歴史表の逐語的全文翻訳ではありません。コード・コマンド・図は原文を共有し、詳細履歴は英語へリンクします。独立した母語編集レビューは未実施です。

catalogを更新して再生成し、ソースハッシュ・言語網羅・リンク・コード一致・公開境界を検査します。LICENSE・上流原文・機械証跡・fixtureは改変しません。文書変更だけで暗号・実機・性能を再検証せず、文書の作業はpush・公開の許可を意味しません。

AIエージェントの設定・指示ファイルはローカル専用でignoreし、Git管理しません。公開一覧へ誤って加えても抽出で拒否します。AI名義の著者・署名を検査し、通常の型名や上流著作権原文は保持します。

## 共通の実行例・図（原文）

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

