# ホスト検証の再実行

<!-- doc-languages:start -->
[English](REPRODUCE-ACCEPTANCE.md) | **日本語** | [Français](REPRODUCE-ACCEPTANCE.fr.md) | [Español](REPRODUCE-ACCEPTANCE.es.md) | [العربية](REPRODUCE-ACCEPTANCE.ar.md) | [简体中文](REPRODUCE-ACCEPTANCE.zh-Hans.md) | [繁體中文](REPRODUCE-ACCEPTANCE.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](REPRODUCE-ACCEPTANCE.md) · 2026-10-29

署名確認済みlibsodiumと固定lockを使い、新しい専有出力先に記録します。macOSはfull Xcodeと一貫した`MACOSX_DEPLOYMENT_TARGET`を明示し、今回のhost条件27.0を旧OS保証と混同しません。Releaseはprocedural macroも`strip=none`とします。

変更した境界だけを試験します。ライブラリを上書きした場合は最終ハッシュを固定し、外部Cのstatic/shared consumerを再確認します。メモリ測定は1プロセス1ケース・実件数とOSのRSS単位を検査し、Darwinはbyte、Linuxはkbyteです。文書変更だけで性能試験を再実行しません。

## 必須の契約・注意

結果は記録された入力・版・ツール・環境の範囲に限ります。同一条件の成功証跡は再利用し、変更・失敗・未確認事項に関係する最小範囲を再試験します。元の失敗を成功へ書き換えず、文書変更だけで暗号／実機／性能を再測定しません。

## 共通の実行例・図（原文）

```sh
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-mls/Cargo.toml -p chrono-protocol-mls-ffi --test product_protocol
CARGO_PROFILE_RELEASE_STRIP=none cargo test --release --locked \
  --manifest-path core/e2ee-media/Cargo.toml --test history06_contract
```

```sh
sh scripts/build_mls_mobile.sh ios-sim
sh scripts/build_mls_mobile.sh android
```


## 関連資料

- [モバイル検証の再実行](REPRODUCE-MOBILE.ja.md)
- [検証範囲と未確認事項](VALIDATION.ja.md)
