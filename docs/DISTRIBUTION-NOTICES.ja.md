# 配布通知とソース提供

<!-- doc-languages:start -->
[English](DISTRIBUTION-NOTICES.md) | **日本語** | [Français](DISTRIBUTION-NOTICES.fr.md) | [Español](DISTRIBUTION-NOTICES.es.md) | [العربية](DISTRIBUTION-NOTICES.ar.md) | [简体中文](DISTRIBUTION-NOTICES.zh-Hans.md) | [繁體中文](DISTRIBUTION-NOTICES.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](DISTRIBUTION-NOTICES.md) · 2026-10-29

Cargo・署名付きsodium・Rust標準ライブラリ／compiler-builtins・NDK資料・MPL本文をハッシュ検証して同梱します。上流の法文を変更しません。正規相対パス・非symlink・正確な一覧を検査し、欠落・追加・改変を拒否します。APKの通知は消費したAARから引き継ぎます。

全Cargo inventoryやランタイム資料は保守的な集合で、正確なlinked SBOMや法的適用判断ではありません。公開ソース抽出だけでは依存ソース提供を満たしません。complete source offerはパッチ済みCargoとsodiumを含め、空のCargo homeでoffline解決します。通知追加だけで同一の暗号試験を再実行せず、実消費物と通知を検証します。

AIエージェントの設定・指示ファイルはローカル専用でignoreし、Git管理しません。公開一覧へ誤って加えても抽出で拒否します。AI名義の著者・署名を検査し、通常の型名や上流著作権原文は保持します。

## 必須の契約・注意

英語LICENSEと上流の法文・著作権原文を保持します。翻訳は案内であり、依存をMITへ再ライセンスせず、法的義務やソース提供を省略しません。機械的な通知収集は適用条件の承認ではありません。

結果は記録された入力・版・ツール・環境の範囲に限ります。同一条件の成功証跡は再利用し、変更・失敗・未確認事項に関係する最小範囲を再試験します。元の失敗を成功へ書き換えず、文書変更だけで暗号／実機／性能を再測定しません。

## 共通の実行例・図（原文）

```mermaid
flowchart LR
 C[Cargo notice inventory plus sodium] --> A[Apple sidecar]
 O[Own MIT plus references] --> B[Android AAR]
 R[Rust standard library / NDK runtime materials] --> G[Uncollected runtime notices]
 classDef old fill:#fee2e2,stroke:#b91c1c,color:#111827;
 class C,A,O,B,R,G old;
```

```mermaid
flowchart LR
 C[Hash-verified Cargo and sodium texts] --> N[Distribution notice tree]
 R[Hash-verified runtime capsule] --> N
 N --> A[Apple sidecar and complete source offer]
 N --> B[AAR assets then consuming APK assets]
 B --> V[Exact names and bytes plus unchanged native/code evidence]
 classDef fixed fill:#dcfce7,stroke:#15803d,color:#111827;
 class C,R,N,A,B,V fixed;
```

