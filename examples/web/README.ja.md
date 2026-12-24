# Webサンプルの起動

<!-- doc-languages:start -->
[English](README.md) | **日本語** | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[文書一覧](../../docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](README.md) · 2026-10-29

Node 22+とローカルビルド済みWeb packageが必要です。build出力の親ではなく、src/・wasm/・node_modules/を含むpackage/をserve.mjsへ渡します。Chromiumでlocalhostを開き、ボタンを押します。npm公開・CDN・relayアカウントは不要です。

毎回短命なWorkerを作り、暗号化・返信・改ざん／replay／誤routing拒否を確認します。平文や秘密stateを画面へ渡しません。ローカルassetのHTTP取得はあります。serverはloopback開発用で本番はbundlerとHTTPSを使用します。check.mjsは画面ボタンを2回押します。

最終の限定点検で、署名の差し替え競合、梱包へのローカル設定混入、Webの保存読込失敗／画面復帰、Android試験の入力・清掃境界を修正しました。変更箇所を再現・回帰検証し、未変更の暗号・実機性能試験は再実行していません。配布用READMEは7ロケールを含め、文書横断リンクは同じ版のソースタグを参照し、そのタグがpushされた後に開けます。

## 共通の実行例・図（原文）

```sh
node examples/web/serve.mjs /path/to/verified-web-package
# Open http://127.0.0.1:8787 in Chromium
```


## 関連資料

- [`build_web_package.py`](../../scripts/build_web_package.py)
