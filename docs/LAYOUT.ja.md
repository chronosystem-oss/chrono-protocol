# ディレクトリと公開方針

<!-- doc-languages:start -->
[English](LAYOUT.md) | **日本語** | [Français](LAYOUT.fr.md) | [Español](LAYOUT.es.md) | [العربية](LAYOUT.ar.md) | [简体中文](LAYOUT.zh-Hans.md) | [繁體中文](LAYOUT.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

更新日: 2026-10-29。共通実装とプラットフォーム別パッケージを同じリポジトリに置き、暗号実装を各環境へ複製しません。

```text
chrono-protocol/
  core/                   Shared Rust components, C ABI and upstream patches
    e2ee-mls/
    e2ee-media/
    e2ee-protocol/
    e2ee-ratchet-contract/
  packages/
    apple/                Swift actor and local Swift Package (SPM)
    android/              JNI/Java adapter, AAR and local Maven package
    web/                  Worker-only MLS/media and encrypted storage
  tests/                  Cross-language/platform consumers and dummy probes
  test-vectors/           Public dummy protocol vectors
  scripts/                Build, package, verification and export tools
  docs/                   Usage, architecture and benchmark guides
  provenance/             Source hashes and notice inventory
  notices/                Preserved upstream legal texts
  PUBLICATION.json        Exact public-source membership
  .cache/                 Ignored generated outputs; never published
```

| 場所 | 現在の状態 |
| --- | --- |
| `core/` | 共通Rust実装・C ABI。各Cargo workspaceと相対依存は維持 |
| `packages/apple/` | SPM・Swift actor・XCFramework準備を実装。公開配布は未実施 |
| `packages/android/` | JNI/Java・Gradle AAR・ローカルMavenを実装。リモート配布は未実施 |
| `packages/web/` | Worker内MLS・添付暗号化・暗号化IndexedDB・npmを実装。ホスト認証・復旧、WebバックアップAPIは別途対応 |
| `tests/` | 共通の利用側テスト。各crate固有のCargoテストはcore内に維持 |

`crates/`を`core/`へ、`bindings/apple/`・`bindings/android/`を`packages/`配下へ移動しました。ビルドスクリプト、現行ガイド、ソースハッシュ、公開許可リストも更新します。Rust・Cargo定義とロック・ABI・JNI/Java・ダミーベクターのバイト列は維持します。

過去の測定記録のパスとハッシュは当時の情報として保持し、移動後のビルド成功とは扱いません。生成キャッシュは移動せず公開もしません。ソースパス変更により次回ビルドで再コンパイルされる可能性があります。旧パスへのシンボリックリンクは設けません。

## 非公開記録と公開境界

兄弟の非公開リポジトリ`chrono-protocol-internal`に保守記録、移動前の凍結ツリー、元のGit bundleを保存しています。SDKの既存Git履歴も非公開です。**この既存履歴を公開リポジトリへpushしません。**

```sh
python3 scripts/export_public_source.py
```

明示許可したファイルだけを、新しい`.cache/public-source/<uuid>`へ書き出します。Git初期化・署名・アップロード・公開は行いません。公開履歴は確認済み出力から新規に作成し、会社名義・連絡先を別途決定します。`AGENTS.md`などのAI設定はローカル専用・Git管理外とし、ignoreして公開対象からも除外します。

パストラバーサル、シンボリックリンク、Git・キャッシュ・env、署名ファイル、一部の秘密情報パターンを拒否します。包括的な秘密情報監査ではありません。例外はハッシュ固定の上流Ed25519公開ドキュメント・DERテストデータのみで、運用鍵は含みません。上流ライセンスは保持します。

XCFramework・AAR・Web成果物は生成物とリリース資産として管理し、ソースへコミットしません。署名・配布鍵は外部の秘密情報管理へ置きます。[公開ゲート](RELEASE-GATES.md)は別途維持します。

[整理後の確認記録](../provenance/LAYOUT-VERIFICATION.json).

[パッケージ実装と署名](PACKAGES.ja.md).

[ローカル学習用サンプル](../examples/README.ja.md)は`examples/{ios,android,web}`へ配置します。
生成プロジェクト・APK・デバッグ鍵は無視対象です。メモリー内のダミー会話であり、製品の永続保存例ではありません。
