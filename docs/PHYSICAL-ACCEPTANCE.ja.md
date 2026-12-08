# Apple実機の限定検証

<!-- doc-languages:start -->
[English](PHYSICAL-ACCEPTANCE.md) | **日本語** | [Français](PHYSICAL-ACCEPTANCE.fr.md) | [Español](PHYSICAL-ACCEPTANCE.es.md) | [العربية](PHYSICAL-ACCEPTANCE.ar.md) | [简体中文](PHYSICAL-ACCEPTANCE.zh-Hans.md) | [繁體中文](PHYSICAL-ACCEPTANCE.zh-Hant.md)

[文書一覧](README.ja.md)
<!-- doc-languages:end -->

> この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。

[英語正本](PHYSICAL-ACCEPTANCE.md) · 2026-10-29

明示許可された2台のiPhoneと外部の署名設定で、独立ダミーアプリを検証します。prepareはビルド／導入せず、その後のxcodebuildはApple開発アカウントに試験IDを登録する場合があります。既存SafeTapやアカウントを操作しません。

smokeはC/Swift・ファイル・解除中のKeychain、conversationは各端末内の2者、crossは端末間の公開KeyPackage/Welcome/暗号文だけの交換です。private state・平文は転送しません。ファイル保護は呼出側が指定した試験入力の属性を確認するもので、全出力の保護保証ではありません。ロック時拒否・Push・Files・大規模性能は別試験です。

## 必須の契約・注意

結果は記録された入力・版・ツール・環境の範囲に限ります。同一条件の成功証跡は再利用し、変更・失敗・未確認事項に関係する最小範囲を再試験します。元の失敗を成功へ書き換えず、文書変更だけで暗号／実機／性能を再測定しません。

## 共通の実行例・図（原文）

```mermaid
flowchart LR
 A[Candidate device slice] --> B[Cross-compile only]
 B --> C[Physical execution unverified]
 classDef pending fill:#fee2e2,color:#111827
 class A,B,C pending
```

```mermaid
flowchart LR
 A[Verify candidate hashes] --> B[Build isolated signed dummy app]
 B --> C[Explicit physical device]
 C --> D[MLS ABI and private file rejection checks]
 D --> E[Exact result and owned cleanup]
 classDef target fill:#dbeafe,color:#111827
 class A,B,C,D,E target
```

```sh
python3 scripts/prepare_apple_device_probe.py --candidate "$CANDIDATE" --team "$TEAM"
```

```sh
xcodebuild -project "$PREPARED/ChronoDeviceProbe.xcodeproj" \
  -scheme ChronoDeviceProbe -configuration Release \
  -destination "platform=iOS,id=$PHONE_A" \
  -derivedDataPath "$PREPARED/DerivedData" -allowProvisioningUpdates build
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode smoke
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode conversation
python3 scripts/test_apple_physical_probe.py --prepared "$PREPARED" \
  --phone-a "$PHONE_A" --phone-b "$PHONE_B" --mode cross
```


## 関連資料

- [検証範囲と未確認事項](VALIDATION.ja.md)
