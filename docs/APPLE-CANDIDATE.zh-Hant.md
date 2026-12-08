# 整合Apple函式庫

<!-- doc-languages:start -->
[English](APPLE-CANDIDATE.md) | [日本語](APPLE-CANDIDATE.ja.md) | [Français](APPLE-CANDIDATE.fr.md) | [Español](APPLE-CANDIDATE.es.md) | [العربية](APPLE-CANDIDATE.ar.md) | [简体中文](APPLE-CANDIDATE.zh-Hans.md) | **繁體中文**

[文件目錄](README.zh-Hant.md)
<!-- doc-languages:end -->

> 此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。

[英文正本](APPLE-CANDIDATE.md) · 2026-10-29

ChronoMLS／ChronoMedia XCFramework面向arm64裝置和arm64模擬器。標頭使用不同命名空間避免同時整合衝突。比對輸入及封裝後的函式庫雜湊並攜帶授權通知。

SPM產生、Swift模組／連結驗證和授權實機試驗分屬不同階段。最低建置17.0不代表iOS17已執行。產物、憑證、profile、裝置ID不進入原始碼。Keychain、檔案保護、DB原子儲存與生命週期由宿主負責。

## 必要契約與注意事項

結果為暫時值。驗證帳號／裝置與固定對方金鑰，檢查owner/generation／revision CAS，原子儲存加密state/outbox/history後才傳送、更新UI或ACK。衝突後重讀重算；空state是不替換，不是刪除。勿記錄秘密或明文，原生操作在UI執行緒外執行。

驗證預期版本與精確檔案清單，透過獨立於產物的可信管道固定公鑰。checksum與發布者簽章不同；一次性／ad-hoc簽章不是正式簽章。不將私鑰、憑證或token加入原始碼。

## 共用執行範例與圖（原文）

```sh
python3 scripts/package_apple_candidate.py --device-libraries "$DEVICE_RELEASE"   --simulator-libraries "$SIMULATOR_RELEASE" --notices "$NOTICE_INVENTORY"
python3 scripts/test_apple_modules.py "$CANDIDATE" --simulator "$SIMULATOR_UUID"
```


## 相關文件

- [套件與散布簽章](PACKAGES.zh-Hant.md)
- [重現行動端驗證](REPRODUCE-MOBILE.zh-Hant.md)
- [Apple實機限定驗證](PHYSICAL-ACCEPTANCE.zh-Hant.md)
- [驗證範圍](VALIDATION.zh-Hant.md)
