# Apple實機限定驗證

<!-- doc-languages:start -->
[English](PHYSICAL-ACCEPTANCE.md) | [日本語](PHYSICAL-ACCEPTANCE.ja.md) | [Français](PHYSICAL-ACCEPTANCE.fr.md) | [Español](PHYSICAL-ACCEPTANCE.es.md) | [العربية](PHYSICAL-ACCEPTANCE.ar.md) | [简体中文](PHYSICAL-ACCEPTANCE.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](PHYSICAL-ACCEPTANCE.md) · 2026-10-29

用明確授權的兩台iPhone和外部簽章設定執行隔離虛構應用。prepare不建置或安裝；後續xcodebuild可能向開發者帳號註冊測試ID。不操作既有SafeTap或帳號。

smoke檢查C/Swift、檔案及解鎖狀態Keychain；conversation檢查各機內雙端；cross只傳公開KeyPackage/Welcome／密文，不傳私有狀態或明文。檔案保護僅驗證呼叫方指定屬性的測試輸入，不保證所有輸出。鎖定拒絕、Push、Files及大規模效能另行驗證。

## 必要契約與注意事項

結果僅適用記錄的輸入、版本、工具和環境。重用相同條件成功證據，僅重測變更、失敗或缺少證明的最小範圍。不將原失敗改寫成功，純文件變更不重測密碼／實機／效能。

## 共用執行範例與圖（原文）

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


## 相關文件

- [驗證範圍](VALIDATION.zh-Hant.md)
