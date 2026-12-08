# セキュリティ方針

<!-- doc-languages:start -->
[English](SECURITY.md) | **日本語** | [Français](SECURITY.fr.md) | [Español](SECURITY.es.md) | [العربية](SECURITY.ar.md) | [简体中文](SECURITY.zh-Hans.md) | [繁體中文](SECURITY.zh-Hant.md)

[文書一覧](docs/README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](SECURITY.md) · 2026-12-08

製品利用をサポートする正式リリースはありません。独立した外部監査は任意・未実施です。内部レビュー・不具合修正・技術検証は必要です。脆弱性はGitHubの非公開の脆弱性報告（Securityタブの「Report a vulnerability」）から報告してください。窓口はリポジトリの公開と同時に有効にし、公知の前に試しの報告で確かめます。対応方針は2026-12-08に承認済みです。実鍵・平文・個人情報・悪用詳細を公開issueへ出さないでください。

BrowserVaultは行の認証と世代／CASを検査しますが、呼出側を認証しません。ownerはURLからではなく認証済み登録情報から決めます。非抽出CryptoKeyもハードウェア隔離やXSS・同一origin侵害・全profile窃取の対策ではありません。外部鍵モード、解除／復旧、独立したDB巻戻しアンカーは別責任です。アカウント変更時はhandleと遅延UI応答を無効化してください。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

プレリリースで製品利用推奨は未実施です。外部監査は任意・未実施で、内部レビュー・既知不具合修正・技術検証・依存ライセンス義務・非公開報告窓口は必要です。ソース公開と正式配布を別判定にします。

## 関連資料

- [リリースレビュー方針](docs/RELEASE-REVIEW-POLICY.ja.md)
- [公開準備の手順](release/SETUP.ja.md)
