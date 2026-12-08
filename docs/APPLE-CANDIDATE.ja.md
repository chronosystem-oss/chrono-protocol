# Appleライブラリの組み込み

<!-- doc-languages:start -->
[English](APPLE-CANDIDATE.md) | **日本語** | [Français](APPLE-CANDIDATE.fr.md) | [Español](APPLE-CANDIDATE.es.md) | [العربية](APPLE-CANDIDATE.ar.md) | [简体中文](APPLE-CANDIDATE.zh-Hans.md) | [繁體中文](APPLE-CANDIDATE.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](APPLE-CANDIDATE.md) · 2026-10-29

ChronoMLS／ChronoMediaのXCFrameworkはarm64実機・arm64シミュレーター用です。ヘッダーを別namespaceに置き、同時利用時の衝突を避けます。入力ライブラリと梱包後のハッシュを照合し、法的通知を同梱します。

SPM生成・Swift module/link確認・許可された実機試験は別段階です。最低ビルド17.0はiOS17動作確認ではありません。生成物と証明書・profile・端末IDはソースに入れません。Keychain／ファイル保護／DB原子保存／復帰処理はホスト側です。

## 必須の契約・注意

結果は保存前の仮結果です。認証済みaccount/device・相手鍵の固定、owner/generation・revision CAS、暗号化state/outbox/historyの原子的保存後にのみ送信／UI公開／受信ACKを行います。競合では再読込・再評価します。空stateは置換なしで、削除ではありません。秘密・平文をログに出さず、ネイティブ処理はUI外へ置きます。

期待バージョンと正確なファイル一覧を照合し、公開鍵は成果物と独立した信頼経路で固定します。checksumと配布者署名は別です。使い捨て／ad-hoc署名を正式署名と呼びません。秘密鍵・証明書・tokenはソースへ入れません。

## 共通の実行例・図（原文）

```sh
python3 scripts/package_apple_candidate.py --device-libraries "$DEVICE_RELEASE"   --simulator-libraries "$SIMULATOR_RELEASE" --notices "$NOTICE_INVENTORY"
python3 scripts/test_apple_modules.py "$CANDIDATE" --simulator "$SIMULATOR_UUID"
```


## 関連資料

- [パッケージと配布署名](PACKAGES.ja.md)
- [モバイル検証の再実行](REPRODUCE-MOBILE.ja.md)
- [Apple実機の限定検証](PHYSICAL-ACCEPTANCE.ja.md)
- [検証範囲と未確認事項](VALIDATION.ja.md)
